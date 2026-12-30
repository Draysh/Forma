//! One catalog application. Hosts provide pixels, time, events, scrolling and the clipboard.
use forma_engine::tokens::ACCENTS as PALETTE;
use forma_engine::*;
use tiny_skia::{IntSize, Pixmap};
pub mod accent;
pub mod commands;
pub mod components;
pub mod designer;
pub mod focus;
mod lake;
pub mod library;
pub mod materials;
pub mod mixer;
pub mod moonrise;
pub mod nightfall;
pub mod postcards;
pub mod quiet;
pub mod reel;
pub mod system;
mod view;
#[cfg(target_arch = "wasm32")]
mod web;

pub const PRESETS: [Spring; 3] = [
    Spring::new(165., 23.),
    Spring::new(320., 12.),
    Spring::new(400., 7.),
];
pub const KEYS: [&str; 4] = ["A", "S", "D", "F"];
pub mod id {
    use forma_engine::Id;
    pub const QUIET: Id = 80;
    pub const FOCUS: Id = 70;
    pub const HOME: Id = 1;
    pub const COMPONENTS: Id = 2;
    pub const MOTION: Id = 3;
    pub const THEME: Id = 4;
    pub const COLOR: Id = 5;
    pub const EXPLORE: Id = 6;
    pub const PRESET: Id = 10;
    pub const STIFFNESS: Id = 13;
    pub const DAMPING: Id = 14;
    pub const COPY: Id = 15;
    pub const REPLAY: Id = 16;
    pub const PLAY: Id = 17;
    pub const SEEK: Id = 18;
    pub const GRAPH: Id = 19;
    pub const KEY: Id = 20;
    pub const TUNE: Id = 24;
    pub const REDUCE: Id = 25;
    pub const TOP: Id = 26;
    pub const RUST: Id = 27;
    pub const SWATCH: Id = 30;
    // 37 opens the mixer. Keep that shortcut and the original swatch IDs stable.
    pub const SWATCH_IDS: [Id; super::PALETTE.len()] = [30, 31, 32, 33, 34, 35, 36, 38];
    pub const PANEL: Id = 40;
    pub const TRAVEL: Id = 41;
    pub const LIGHTS: Id = 42;
    pub const RESET: Id = 43;
    pub const STYLE: Id = 44;
    pub const COMPARE: Id = 45;
    pub const DEMO: Id = 46;

    pub const SCENE: Id = 49;
    pub const RUN: Id = 50;
    pub const PAUSE_SCENE: Id = 48;
}
use id::*;
#[derive(Clone, Copy, Debug, Default)]
pub struct Layout {
    pub width: f32,
    pub left: f32,
    pub inner: f32,
    pub editor: f32,
    pub bench: f32,
    pub footer: f32,
    pub height: f32,
    pub mobile: bool,
}
impl Layout {
    pub fn new(w: f32) -> Self {
        let inner = (w * 0.9).min(1180.);
        let mobile = w < 755.;
        let editor = if w < 560. {
            310. + w * 0.68
        } else {
            (inner * 0.72).max(438.)
        };
        let bench = editor + if mobile { 787. } else { 536. };
        let footer = bench + if mobile { 404. } else { 280. };
        Self {
            width: w,
            left: (w - inner) * 0.5,
            inner,
            editor,
            bench,
            footer,
            height: footer + 94. + w.min(2000.) * 0.329,
            mobile,
        }
    }
}
pub struct Studio {
    pub nightfall: nightfall::Nightfall,
    pub reel: reel::Reel,
    pub designer: designer::Designer,
    pub quiet: quiet::Quiet,
    pub focus: focus::Focus,
    viewport_height: Option<f32>,
    pub volume: Option<Volume>,
    pub components: components::Components,
    pub keyboard: bool,
    pub materials: bool,
    pub study: materials::Study,
    pub ui: Controls,
    pointer_focus: Option<Id>,
    pub layout: Layout,
    pub scale: f32,
    pub image: Pixmap,
    background: Pixmap,
    fonts: Fonts,
    crescent: std::cell::OnceCell<Pixmap>,
    horizon: std::cell::OnceCell<Pixmap>,
    tile: Option<usize>,
    transparent_tile: bool,
    dirty: bool,
    pub spring: Spring,
    pub duration: f32,
    pub position: f32,
    pub playing: bool,
    pub tuned: bool,
    pub light: bool,
    custom: Option<Ink>,
    color: usize,
    picker: bool,
    pub travel: f32,
    pub backlight: bool,
    pub scroll: Option<f32>,
    pub copy: Option<String>,
    notice: Option<(Id, bool, f32)>,
    os_reduce: bool,
    reduce: bool,
}
impl Default for Studio {
    fn default() -> Self {
        let spring = PRESETS[1];
        Self {
            ui: Controls::default(),
            pointer_focus: None,
            nightfall: Default::default(),
            reel: Default::default(),
            designer: designer::Designer::default(),
            quiet: quiet::Quiet::default(),
            focus: focus::Focus::default(),
            viewport_height: None,
            volume: None,
            components: components::Components::default(),
            keyboard: false,
            materials: false,
            study: materials::Study::default(),
            layout: Layout::default(),
            scale: 1.,
            fonts: Fonts::default(),
            image: Pixmap::new(1, 1).unwrap(),
            background: Pixmap::new(1, 1).unwrap(),
            crescent: Default::default(),
            horizon: Default::default(),
            tile: None,
            transparent_tile: false,
            dirty: true,
            spring,
            duration: spring.duration(),
            position: 0.267,
            playing: false,
            tuned: true,
            light: false,
            custom: None,
            color: 0,
            picker: false,
            travel: KeyStyle::default().travel,
            backlight: true,
            scroll: None,
            copy: None,
            notice: None,
            os_reduce: false,
            reduce: false,
        }
    }
}

// Keep the two existing allocations across nearby viewports. A smaller host
// must not pin a previously maximized window's full-size backing store.
fn resized_surface(surface: Pixmap, size: IntSize, clear: bool) -> Pixmap {
    let len = size.width() as usize * size.height() as usize * 4;
    let mut bytes = surface.take();
    let spare = bytes.capacity().saturating_sub(len);
    // A drag growing past the last high-water mark should not allocate two
    // new buffers for every pixel. Skip headroom on initial or large jumps.
    if bytes.capacity() < len && len - bytes.capacity() <= len / 8 {
        drop(bytes);
        bytes = Vec::with_capacity(len + (len / 8).min(512 * 1024));
    }
    if bytes.capacity() < len || spare > (len / 2).min(2 * 1024 * 1024) {
        drop(bytes);
        return Pixmap::new(size.width(), size.height()).unwrap();
    }
    // The public bitmap is transparent until render. The private backdrop
    // is completely repainted before the next copy, so keep its prefix.
    if clear {
        bytes.clear();
    }
    bytes.resize(len, 0);
    Pixmap::from_vec(bytes, size).unwrap()
}

impl Studio {
    /// Isolate one example for a small embedded surface without Studio chrome.
    pub fn preview(&mut self, index: usize) {
        // The landing page pairs its lake controls with the same catalog widgets.
        if index == 1
            && (self.components.accent.visible
                || (self.components.visible && !self.components.library.visible))
        {
            self.ui.set_couture(true);
        }
        self.tile = Some(index);
        self.dirty = true;
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale)
        }
    }
    /// Retained backdrop and painted tile data, excluding bookkeeping.
    pub fn cached_material_bytes(&self) -> usize {
        self.fonts.cached_material_bytes()
    }
    /// The page can use spare vertical space in a tall host. Retain it when
    /// switching views without a resize event.
    pub fn resize_viewport(&mut self, width: f32, height: f32, scale: f32) {
        self.viewport_height = (height.is_finite() && height > 0.).then_some(height.min(4096.));
        self.resize(width, scale);
    }
    pub fn resize(&mut self, width: f32, scale: f32) {
        let w = width.clamp(if self.transparent_tile { 240. } else { 300. }, 7680.);
        let mut l = Layout::new(w);
        if self.components.moonrise.visible {
            moonrise::layout(&mut l, self.viewport_height.unwrap_or(0.));
        } else if self.reel.visible {
            self.reel.layout(&mut l, self.viewport_height.unwrap_or(0.));
        } else if self.components.postcards.visible {
            self.components
                .postcards
                .layout(&mut l, self.viewport_height.unwrap_or(0.));
        } else if self.nightfall.visible {
            self.nightfall
                .layout(&mut l, self.viewport_height.unwrap_or(0.));
        } else if self.designer.visible {
            l.mobile = w < 858.;
            l.inner = if l.mobile {
                (w - 44.).min(460.)
            } else {
                (w * 0.89).min(1112.)
            };
            l.left = (w - l.inner) / 2.;
            l.height = self
                .viewport_height
                .unwrap_or(0.)
                .max(if self.designer.system {
                    system::height(l.inner, l.mobile)
                } else {
                    designer::Designer::height(w)
                });
        } else if self.components.accent.visible {
            l.mobile = w < 800.;
            l.inner = if l.mobile {
                (w - 44.).min(422.)
            } else {
                (w * 0.9).min(1000.)
            };
            l.left = (w - l.inner) / 2.;
            l.height = self
                .viewport_height
                .unwrap_or(0.)
                .max(if l.mobile { 808. } else { 680. });
        } else if self.quiet.visible {
            l.mobile = w < 770.;
            l.inner = if l.mobile {
                (w - 44.).min(422.)
            } else {
                (w * 0.88).min(866.)
            };
            l.left = (w - l.inner) / 2.;
            l.height = self
                .viewport_height
                .unwrap_or(0.)
                .max(if l.mobile { 784. } else { 700. });
        } else if self.focus.visible {
            l.mobile = w < 850.;
            l.inner = if l.mobile {
                (w - 44.).min(404.)
            } else {
                (w * 0.88).min(1060.)
            };
            l.left = (w - l.inner) / 2.;
            l.height = if l.mobile {
                self.viewport_height.unwrap_or(l.inner + 412.).max(646.)
            } else {
                self.viewport_height.unwrap_or(690.).max(614.)
            };
        } else if self.volume.is_some() {
            l.inner = (w - 44.).min(440.);
            l.left = (w - l.inner) * 0.5;
            l.height = 524.;
        } else if self.components.library.visible && self.ui.moonrise() {
            self.components
                .library
                .moon_layout(&mut l, self.viewport_height.unwrap_or(0.));
        } else if self.components.library.visible {
            l.mobile = w < 960.;
            l.inner = if l.mobile {
                (w - 44.).min(520.)
            } else {
                (w * 0.91).min(1220.)
            };
            l.left = (w - l.inner) / 2.;
            l.height = self.components.library.height(w);
        } else if self.components.visible {
            l.mobile = w < 780.;
            l.inner = if l.mobile {
                (w - 44.).min(456.)
            } else {
                (w * 0.86).min(964.)
            };
            l.left = (w - l.inner) / 2.;
            l.height = if l.mobile { 1138. } else { 798. };
        } else if self.materials {
            l.inner = if w < 860. {
                (w - 44.).min(430.)
            } else {
                (w * 0.91).min(1320.)
            };
            l.left = (w - l.inner) / 2.;
            l.height = self.study.canvas_height(w);
        } else if self.keyboard {
            l.inner = (w - 44.).min(448.);
            l.left = (w - l.inner) / 2.;
            l.height = 708.;
        }
        if self.ui.moonrise() && (self.components.visible || self.keyboard) {
            l.height = l.height.max(self.viewport_height.unwrap_or(0.));
        }
        if self.tile.is_some() {
            let (padding, min_height) = if self.transparent_tile {
                (16., 64.)
            } else {
                (48., 156.)
            };
            l.inner = (w - padding).min(422.);
            l.left = (w - l.inner) / 2.;
            l.height = self.viewport_height.unwrap_or(220.).max(min_height);
        }
        // Keep the two backing surfaces bounded on high-DPI displays.
        let s = scale
            .clamp(0.5, 3.)
            .min((12500000. / (w * l.height)).sqrt());
        if self.layout.width == w && self.scale == s && self.layout.height == l.height {
            self.layout = l;
            return;
        }
        self.layout = l;
        self.scale = s;
        let size = IntSize::from_wh((w * s).round() as u32, (l.height * s).ceil() as u32).unwrap();
        // Pixmap::take consumes its owner. Park the resized image in the
        // background slot so we only need one temporary pixel for both.
        let image = std::mem::replace(&mut self.image, Pixmap::new(1, 1).unwrap());
        let background =
            std::mem::replace(&mut self.background, resized_surface(image, size, true));
        self.image = std::mem::replace(
            &mut self.background,
            resized_surface(background, size, false),
        );
        self.dirty = true;
    }
    pub fn show_focus(&mut self) {
        self.change_view(false, false, false, false);
        self.focus.visible = true;
        self.ui.cancel();
        self.ui.focus = None;
        self.ui.hover = None;
        self.playing = false;
        self.picker = false;
        self.dirty = true;
        self.scroll = Some(0.);
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale)
        }
    }
    pub fn show_volume(&mut self, max: u16) {
        self.change_view(false, false, false, false);
        self.volume = Some(mixer::initial(max));
        self.ui.cancel();
        self.ui.focus = None;
        self.dirty = true;
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale);
        }
    }
    pub fn show_keyboard(&mut self, keyboard: bool) {
        self.change_view(keyboard, false, false, false)
    }
    pub fn show_materials(&mut self) {
        self.show_comparison(false)
    }
    pub fn show_comparison(&mut self, isolated: bool) {
        self.change_view(false, true, isolated, false)
    }
    pub fn show_library(&mut self, section: usize) {
        if !self.components.library.visible {
            self.show_components();
        }
        self.components.library.open(section);
        self.components.running = false;
        self.components.menu = None;
        self.ui.cancel();
        self.ui.focus = None;
        self.ui.hover = None;
        self.picker = false;
        self.notice = None;
        self.scroll = Some(0.);
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale)
        }
    }
    pub fn show_components(&mut self) {
        self.change_view(false, false, false, true)
    }
    fn change_view(&mut self, keyboard: bool, materials: bool, isolated: bool, components: bool) {
        if !self.components.moonrise.visible
            && !self.components.accent.visible
            && !self.components.postcards.visible
            && !self.reel.visible
            && !self.nightfall.visible
            && !self.quiet.visible
            && !self.focus.visible
            && self.volume.is_none()
            && !self.components.library.visible
            && self.components.visible == components
            && self.keyboard == keyboard
            && self.materials == materials
            && self.study.isolated == isolated
        {
            return;
        }
        self.reel.leave();
        self.components.postcards.leave();
        self.nightfall.visible = false;
        self.nightfall.overlay = Overlays::default();
        self.designer.visible = false;
        self.components.moonrise.visible = false;
        self.components.moonrise.menu = false;
        self.components.accent.visible = false;
        self.quiet.visible = false;
        self.focus.visible = false;
        self.volume = None;
        self.components.library.visible = false;
        self.components.library.overlay = None;
        self.components.visible = components;
        self.components.running = false;
        self.components.menu = None;
        self.dirty = true;
        self.study.isolated = isolated;
        self.study.stop();
        self.materials = materials;

        self.keyboard = keyboard;
        self.ui.cancel();
        self.ui.focus = None;
        self.picker = false;
        self.playing = false;
        self.notice = None;
        self.scroll = Some(0.);
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale)
        }
    }
    pub fn set_glass(&mut self, glass: bool) {
        if self.ui.theme.glass != glass {
            self.ui.theme.glass = glass;
            self.dirty = true;
        }
    }
    /// Switch glass styles without resetting the scene or interrupting motion.
    pub fn set_liquid(&mut self, liquid: bool) {
        self.set_glass(true);
        if self.ui.theme.liquid != liquid {
            self.ui.theme.liquid = liquid;
            self.dirty = true;
        }
    }
    pub fn set_os_reduce(&mut self, reduce: bool) {
        self.os_reduce = reduce;
        self.ui.reduced = self.reduce || reduce;
        if self.ui.reduced {
            self.playing = false
        }
    }
    fn tune(&mut self, s: Spring) {
        self.spring = s;
        self.duration = s.duration();
        self.position = self.position.min(self.duration);
        self.playing = false;
        self.notice = None;
    }
    fn replay(&mut self, explicit: bool) {
        self.playing = explicit || !self.ui.reduced;
        self.position = if self.playing {
            0.
        } else {
            self.duration * 0.34
        };
    }
    pub fn pointer(&mut self, phase: u8, x: f32, y: f32) {
        // Both normal actions and outside-click interceptors can dismiss an
        // overlay. Keep Tab focus, but defer the ring until keyboard navigation.
        let overlay = |s: &Self| {
            (
                s.components.library.overlay,
                s.nightfall.overlay.top(),
                s.components.postcards.overlay.top(),
                s.reel.room.overlay.top(),
            )
        };
        let before = overlay(self);
        self.dispatch_pointer(phase, x, y);
        if self.ui.couture() && before != overlay(self) {
            self.pointer_focus = self.ui.focus;
        }
    }

    fn dispatch_pointer(&mut self, phase: u8, x: f32, y: f32) {
        if self.nightfall.visible
            && !self.commands_open()
            && !self.picker
            && self.nightfall.intercept(&mut self.ui, phase, x, y)
        {
            return;
        }
        if self.components.postcards.visible
            && !self.commands_open()
            && !self.picker
            && self
                .components
                .postcards
                .intercept(&mut self.ui, phase, x, y)
        {
            return;
        }
        if self.reel.visible
            && !self.commands_open()
            && !self.picker
            && self.reel.pointer(&mut self.ui, phase, x, y)
        {
            return;
        }
        if self.components.moonrise.visible && !self.commands_open() {
            self.moon_pointer(phase, x, y);
            return;
        }
        let action = self.ui.pointer(phase, x, y);
        if self.reel.room.mixer {
            if let Some(Action::Set(id @ reel::GAIN..=637, value)) = action {
                let value = if (value - 100.).abs() < 6. {
                    100.
                } else {
                    value
                };
                self.reel.apply(Action::Set(id, value), true);
                return;
            }
        }
        if let Some(cmd) = &mut self.components.launcher {
            if phase == 1 && !cmd.bounds.contains(x, y) {
                self.dismiss_commands();
                return;
            }
            if phase == 0 && !self.ui.dragging(commands::QUERY) {
                if let Some(id) = self.ui.hover {
                    cmd.menu.point(commands::QUERY, id)
                }
            }
        }
        if self.reel.room.visible
            || self.components.postcards.visible
            || self.components.visible
            || self.components.accent.visible
            || self.commands_open()
        {
            if phase == 1
                && self.components.library.overlay.is_some()
                && !self.components.library.modal_bounds.contains(x, y)
            {
                self.cancel();
                return;
            }
            if phase == 1
                && self.components.menu.is_some()
                && !matches!(self.ui.hover, Some(205 | 206 | 220..=222 | 230..=232))
            {
                self.components.menu = None;
                // A visible editor or track accepts the press that closes the
                // menu. Options overlapping it already won the hit test above.
                if !matches!(
                    self.ui.hover,
                    Some(components::NAME | components::TAG | components::AMP)
                ) {
                    self.ui.cancel_pointer();
                    return;
                }
            }
            if phase <= 1 {
                if let Some(hit) = self
                    .ui
                    .hits
                    .iter()
                    .find(|h| h.role == Role::Text && self.ui.dragging(h.id))
                {
                    if let Some(field) = self.components.field(hit.id) {
                        field.select_at(x - hit.rect.x, phase == 0);
                        self.ui.focus = Some(hit.id);
                    }
                }
            }
        }
        if !self.commands_open()
            && self.materials
            && phase == 1
            && self.ui.hover.is_some_and(|id| id >= materials::FIRST)
        {
            self.study.stop();
        }
        if phase == 1
            && self.picker
            && !matches!(self.ui.hover, Some(COLOR | 30..=38 | designer::OPEN))
        {
            self.picker = false;
        }
        if let Some(a) = action {
            self.apply_pointer(a)
        }
    }
    fn apply_pointer(&mut self, action: Action) {
        self.apply(action);
        if let Action::Set(id, _) = action {
            if (self.ui.moonrise() || self.components.moonrise.visible)
                && self
                    .ui
                    .hit(id)
                    .is_some_and(|h| matches!(h.role, Role::Slider { .. }))
            {
                self.pointer_focus = Some(id);
            }
        }
    }
    pub fn submit_field(&mut self, id: Id) {
        if id == moonrise::NAME && self.components.moonrise.visible {
            self.ui.focus = None;
        } else if id == reel::cutroom::SEARCH_CLIPS && self.reel.room.gallery.visible {
            self.submit_gallery();
        } else if id == reel::cutroom::FIND && self.reel.room.visible {
            self.submit_filter();
        } else if self.components.postcards.visible && (500..560).contains(&id) {
            self.apply(Action::Activate(id));
        } else if id == accent::HEX {
            self.read_hex(true)
        } else if id == commands::QUERY {
            self.command_action(Action::Activate(id))
        } else if id == library::SEARCH {
            if let Some(i) = self.components.library.first_match_in(self.ui.moonrise()) {
                self.show_library(i)
            }
        } else {
            self.components.library.submit(id)
        }
    }
    pub fn menu_key(&mut self, direction: i32) -> Option<Id> {
        if self.components.moonrise.visible && !self.commands_open() {
            return self.components.moonrise.menu_key(&mut self.ui, direction);
        }
        let id = self.components.menu.or(self.ui.focus)?;
        if !self.components.visible || !matches!(id, components::SHAPE | components::SPEED) {
            return None;
        }
        let first = if id == components::SHAPE {
            components::OPTIONS
        } else {
            components::OPTIONS + 10
        };
        let index = if self.components.menu.is_none() {
            self.components.menu = Some(id);
            self.components.choice(id) as i32
        } else {
            let current = self
                .ui
                .focus
                .filter(|f| (first..first + 3).contains(f))
                .map_or(self.components.choice(id) as i32, |f| (f - first) as i32);
            (current + direction).rem_euclid(3)
        };
        self.ui.focus = Some(first + index as Id);
        self.ui.focus
    }
    pub fn key(&mut self, id: Id, down: bool) {
        if self.components.visible && (KEY..KEY + 4).contains(&id) {
            if let Some(key) = self.components.library.motion_key(id - KEY) {
                self.ui.key(key, down);
            }
            return;
        }
        if self.materials && self.study.key(id, down) {
            return;
        }
        if let Some(a) = self.ui.key(id, down) {
            self.apply(a)
        }
    }
    /// Switching to a call or chat should not tear down the presentation.
    pub fn focus_lost(&mut self) {
        if self.reel.room.cinema && !self.commands_open() {
            self.ui.cancel();
            self.reel.modifiers(false, false);
        } else {
            self.cancel();
        }
    }

    pub fn cancel(&mut self) {
        if self.commands_open() {
            self.dismiss_commands();
            return;
        }
        self.ui.cancel();
        if self.components.moonrise.visible && self.components.moonrise.menu {
            self.components.moonrise.menu = false;
            self.ui.focus = Some(moonrise::ACCENT);
        }
        if self.components.postcards.visible {
            self.components.postcards.escape(&mut self.ui);
        }
        if self.reel.visible {
            if self.reel.room.cinema && !self.picker {
                self.apply(Action::Activate(reel::cutroom::CINEMA));
                return;
            }
            if self.reel.room.gallery.visible && self.reel.room.overlay.top().is_none() {
                if self.reel.room.gallery.settings_open() && !self.picker {
                    self.gallery_action(Action::Activate(reel::cutroom::PREFERENCES));
                    return;
                }
                self.reel.room.gallery.clear();
            }
            self.reel.room.cancel();
            self.reel.room.overlay.close(&mut self.ui);
            self.reel.pause();
            self.reel.timeline.cancel()
        }
        if self.nightfall.visible {
            self.nightfall.overlay.close(&mut self.ui);
            self.nightfall.list.pointer(3, 0., 0.);
        }
        if self.components.library.visible && self.components.library.browsing && self.ui.moonrise()
        {
            self.components.library.browsing = false;
            self.ui.focus = Some(library::BROWSE);
            self.resize(self.layout.width, self.scale);
        }
        if let Some(id) = self.components.library.overlay.take() {
            self.ui.focus = Some(id)
        } else if self.components.library.visible {
            if let Some(target) = self.components.library.dismiss_inline(self.ui.focus) {
                self.ui.focus = Some(target)
            }
        }
        if let Some(id) = self.components.menu.take() {
            self.ui.focus = Some(id)
        }
        self.study.stop();
        self.picker = false;
    }
    pub fn apply(&mut self, action: Action) {
        self.pointer_focus = None;
        let l = self.layout;
        if action == Action::Activate(commands::OPEN) {
            self.toggle_commands();
            return;
        }
        if self.commands_open() {
            self.command_action(action);
            return;
        }
        if self.components.moonrise.visible && self.moon_action(action) {
            return;
        }
        if self.components.postcards.visible {
            if action == Action::Activate(id::HOME) {
                self.show_library(0);
                return;
            }
            if matches!(
                action,
                Action::Activate(500..560) | Action::Set(500..560, _)
            ) {
                self.components.postcards.apply(&mut self.ui, action);
                return;
            }
        }
        if self.reel.visible {
            if action == Action::Activate(id::HOME) {
                self.show_library(0);
                return;
            }
            if self.reel.room.visible
                && action == Action::Activate(reel::cutroom::CINEMA)
                && self.reel.room.overlay.top().is_none()
                && !self.reel.room.gallery.visible
                && !self.reel.room.mixer
            {
                self.ui.cancel();
                self.reel.room.cancel();
                self.reel.timeline.cancel();
                self.reel.room.cinema = !self.reel.room.cinema;
                self.arrive_at_player();
                self.ui.focus = self.ui.focus.map(|_| {
                    if self.reel.room.cinema {
                        reel::PLAY
                    } else {
                        reel::cutroom::CINEMA
                    }
                });
                self.resize(self.layout.width, self.scale);
                self.scroll = Some(0.);
                return;
            }
            if self.reel.room.cinema
                && !matches!(action, Action::Activate(reel::PLAY..=reel::VIDEO))
            {
                return;
            }
            if self.reel.room.visible && self.gallery_action(action) {
                return;
            }
            if self.reel.room.visible
                && self.reel.room.overlay.top().is_none()
                && (action == Action::Activate(reel::cutroom::MIXER)
                    || self.reel.room.mixer && action == Action::Activate(reel::cutroom::INSPECT))
            {
                self.ui.cancel();
                self.reel.room.cancel();
                self.reel.timeline.cancel();
                let next = if action == Action::Activate(reel::cutroom::INSPECT) {
                    self.reel.room.inspecting = !self.reel.room.inspecting;
                    reel::cutroom::INSPECT
                } else {
                    self.reel.room.inspecting = false;
                    self.reel.room.mixer = !self.reel.room.mixer;
                    self.arrive_at_player();
                    reel::cutroom::MIXER
                };
                self.ui.focus = self.ui.focus.map(|_| next);
                self.resize(self.layout.width, self.scale);
                self.scroll = Some(0.);
                return;
            }
            if self.reel.room.visible
                && !self.reel.room.mixer
                && self.reel.room.overlay.top().is_none()
                && self.file_action(action)
            {
                return;
            }
            if self.reel.room.mixer && matches!(action, Action::Activate(reel::UNDO | reel::REDO)) {
                self.ui.cancel_pointer();
                self.reel.timeline.cancel();
            }
            if self.reel.room_action(&mut self.ui, action) {
                return;
            }
            if matches!(action,Action::Activate(600..668|reel::CLIP..=reel::LAST_CLIP)|Action::Set(600..668,_))
            {
                let gesture = matches!(action,Action::Set(id,_) if self.ui.dragging(id));
                self.reel.apply(action, gesture);
                return;
            }
        }
        if self.nightfall.visible && self.night_action(action) {
            return;
        }
        if action == Action::Activate(designer::OPEN) {
            self.read_hex(true);
            self.show_designer();
            return;
        }
        if self.designer.visible && self.design_action(action) {
            return;
        }
        if matches!(action, Action::Activate(accent::OPEN | accent::CATALOG)) {
            self.show_accent();
            return;
        }
        if self.components.accent.visible && self.accent_action(action) {
            return;
        }
        // Keep successive wheel or key events coherent before the next frame.
        if let Action::Set(id, v) = action {
            if let Some(Hit {
                role: Role::Wheel { count, value },
                ..
            }) = self.ui.hits.iter_mut().find(|h| h.id == id)
            {
                *value = v.round().clamp(0., (*count - 1) as f32) as u8;
            }
        }
        if self.components.library.visible && action == Action::Activate(QUIET) {
            self.show_quiet();
            return;
        }
        if self.quiet.visible && self.quiet_action(action) {
            return;
        }
        if self.components.library.visible && action == Action::Activate(FOCUS) {
            self.show_focus();
            return;
        }
        if self.focus.visible {
            if action == Action::Activate(HOME) {
                self.show_library(self.components.library.section);
                return;
            }
            if self.focus.apply(action) {
                return;
            }
        }
        if let Some(v) = &mut self.volume {
            if v.apply(mixer::LEVEL, action) {
                self.notice = None;
                return;
            }
            match action {
                Action::Activate(mixer::RESTORE_LEVEL) => {
                    *v = mixer::initial(v.maximum());
                    self.notice = None;
                    return;
                }
                Action::Activate(mixer::COPY_LEVEL) => {
                    self.copy = Some(format!(
                        r#"{{"level":{},"maximum":{},"muted":{}}}"#,
                        v.level(),
                        v.maximum(),
                        v.muted
                    ));
                    self.notice = Some((mixer::COPY_LEVEL, false, 0.));
                    return;
                }
                Action::Activate(HOME) => {
                    self.show_library(0);
                    return;
                }
                _ => {}
            }
        }
        if self.materials {
            self.study.apply(action);
        }
        if self.components.library.visible {
            if let Action::Activate(id) = action {
                if (library::NAV..library::NAV + library::COUNT as Id).contains(&id) {
                    self.show_library((id - library::NAV) as usize);
                    return;
                }
                if id == library::NEXT {
                    self.show_library((self.components.library.section + 1) % library::COUNT);
                    return;
                }
                if id == library::EDITOR {
                    self.show_components();
                    return;
                }
                if self.ui.moonrise() && self.components.library.cancel_load(id) {
                    return;
                }
                let text = if self.ui.moonrise() {
                    self.components.library.moon_copy(id, self.ui.couture())
                } else {
                    self.components.library.copy_text(id)
                };
                if let Some(text) = text {
                    self.copy = Some(text);
                    self.notice = Some((id, false, 0.));
                }
            }
            if let Action::Activate(id) = action {
                if let Some(color) = self.components.library.swatch(id) {
                    self.choose_preset(color);
                }
            }
            let old = self.components.library.overlay;
            self.components.library.apply(action);
            if let Action::Activate(id) = action {
                if self.ui.focus.is_some() && !self.components.library.reference {
                    if let Some(target) = self.components.library.focus_after(id) {
                        self.ui.focus = Some(target)
                    }
                }
            }
            let new = self.components.library.overlay;
            if old != new {
                self.ui.focus = new.map(|id| id + 1).or(old);
            }
            if self.ui.moonrise()
                && self.layout.mobile
                && self.components.library.reflow_after(action)
            {
                self.resize(l.width, self.scale);
            }
            if action == Action::Activate(library::BROWSE) {
                self.resize(l.width, self.scale);
                self.scroll = Some(0.);
            }
        } else if self.components.visible {
            let menu = self.components.menu;
            self.components.apply(action);
            if let Action::Activate(components::CLONE) = action {
                self.copy = Some(self.components.preset());
                self.notice = Some((components::CLONE, false, 0.));
            } else if let Action::Activate(220..=222 | 230..=232) = action {
                if self.ui.focus.is_some() {
                    self.ui.focus = menu
                }
            } else if matches!(action, Action::Activate(components::RESTORE)) {
                self.notice = None;
            }
        }
        match action {
            Action::Set(TRAVEL, v) => {
                self.travel = v.round().clamp(1., 9.);
                self.notice = None;
            }
            Action::Set(STIFFNESS, v) => {
                self.tune(Spring::new(v.round().clamp(40., 420.), self.spring.damping))
            }
            Action::Set(DAMPING, v) => {
                self.tune(Spring::new(self.spring.stiffness, v.round().clamp(4., 75.)))
            }
            Action::Set(SEEK | GRAPH, v) => {
                self.playing = false;
                self.position = (v * 0.001).clamp(0., self.duration)
            }
            Action::Activate(id) => match id {
                COMPARE => self.show_materials(),
                SCENE => self.show_comparison(!self.study.isolated),
                PANEL if self.ui.moonrise() && self.keyboard => {
                    self.show_library(self.components.library.section)
                }
                PANEL | library::KEYBOARD_DEMO => self.show_keyboard(!self.keyboard),
                LIGHTS => {
                    self.backlight = !self.backlight;
                    self.notice = None;
                    if self.backlight {
                        self.ui.illuminate(KEY);
                    }
                }
                RESET => {
                    self.tune(PRESETS[1]);
                    self.travel = KeyStyle::default().travel;
                    self.backlight = true;
                    self.ui.illuminate(KEY);
                }
                STYLE => {
                    self.copy=Some(format!(
                        "forma_engine::KeyStyle {{\n    travel: {:.1},\n    release: forma_engine::Spring::new({:.1}, {:.1}),\n    backlight: {},\n}}",
                        self.travel,self.spring.stiffness,self.spring.damping,self.backlight
                    ));
                    self.notice = Some((id, false, 0.));
                }
                HOME if self.ui.moonrise() && (self.components.visible || self.keyboard) => {
                    self.show_library(self.components.library.section)
                }
                HOME if self.components.visible => self.show_keyboard(false),
                TOP | HOME => self.scroll = Some(0.),
                COMPONENTS if self.ui.moonrise() => {
                    self.show_library(self.components.library.section)
                }
                COMPONENTS => self.show_library(0),
                EXPLORE => self.show_components(),
                MOTION if self.components.visible => self.show_comparison(true),
                MOTION => self.scroll = Some(l.editor - 48.),
                COLOR => self.picker = !self.picker,
                THEME => {
                    self.light = !self.light;
                    if self.components.accent.visible && self.custom.is_none() {
                        self.sync_accent()
                    }
                    self.dirty = true;
                }
                id if SWATCH_IDS.contains(&id) => {
                    self.choose_preset(SWATCH_IDS.iter().position(|&key| key == id).unwrap());
                    if self.ui.focus.is_some() {
                        self.ui.focus = Some(COLOR)
                    }
                }
                10..=12 => {
                    self.tune(PRESETS[(id - PRESET) as usize]);
                    if self.keyboard {
                        self.ui.illuminate(KEY)
                    } else {
                        self.replay(false)
                    }
                }
                PLAY => {
                    if self.position >= self.duration {
                        self.position = 0.
                    }
                    self.playing = !self.playing
                }
                REPLAY => self.replay(true),
                TUNE => self.tuned = !self.tuned,
                REDUCE => {
                    self.reduce = !self.reduce;
                    self.set_os_reduce(self.os_reduce)
                }
                20..=23 => {
                    if self.tuned && !self.keyboard {
                        self.replay(false)
                    }
                }
                COPY | RUST => {
                    self.copy = Some(if id == COPY {
                        self.spring.css()
                    } else {
                        format!(
                            "let spring = forma_engine::Spring::new({:.1}, {:.1});",
                            self.spring.stiffness, self.spring.damping
                        )
                    });
                    self.notice = Some((id, false, 0.));
                }
                _ => {}
            },
            _ => {}
        }
    }
    pub fn copied(&mut self, ok: bool) {
        if let Some((id, _, _)) = self.notice {
            self.notice = Some((id, ok, 1.3));
        }
    }
    /// Monotonic host clock, including time spent asleep between events.
    pub fn sync_clock(&mut self, now: f64) {
        self.focus.sync(now);
        self.reel.sync_clock(now);
    }
    /// Seconds until the next scheduled repaint, or zero to sleep.
    pub fn timeout(&self) -> f32 {
        if self.focus.visible {
            self.focus.timer.next_tick().unwrap_or(0.)
        } else if self.materials && !self.study.isolated && !self.study.paused && !self.ui.reduced {
            0.032
        } else {
            self.notice.map_or(0., |n| n.2)
        }
    }
    pub fn render(&mut self, dt: f32) -> bool {
        self.gallery_search();
        self.read_hex(false);
        if self.dirty {
            let appearance = self.appearance();
            let accent = if self.light {
                appearance.light_accent
            } else {
                appearance.dark_accent
            };
            self.ui.theme = Theme {
                design: self.ui.theme.design,
                glass: self.ui.theme.glass,
                liquid: self.ui.theme.liquid,
                ..Theme::new(self.light, accent)
            };
            if self.ui.moonrise() {
                self.ui.theme = self.profile_colors(self.ui.theme);
            }
            self.paint_background();
            self.dirty = false;
        }
        if self.playing {
            self.position = (self.position + dt).min(self.duration);
            if self.position >= self.duration {
                self.playing = false
            }
        }
        if let Some((id, ok, t)) = self.notice {
            if t > 0. {
                self.notice = if t > dt { Some((id, ok, t - dt)) } else { None }
            }
        }

        let catalog = self.components.library.visible
            && self.components.library.advance_input(
                dt,
                self.ui.reduced,
                self.ui.hover,
                self.ui.focus,
            );
        if self.components.visible {
            self.components.advance(dt);
        }
        let demo = self.materials && self.study.tick(self.ui.reduced, dt);
        self.ui
            .begin(if self.focus.visible { dt.min(0.05) } else { dt });
        self.image
            .data_mut()
            .copy_from_slice(self.background.data());
        self.paint_controls(dt);
        self.ui.moving || catalog || self.playing || demo || self.components.running
    }
}

#[cfg(test)]
mod resize_tests {
    use super::*;

    fn player() -> Studio {
        let mut s = Studio::default();
        s.set_liquid(true);
        s.show_player();
        s.resize_viewport(1280., 840., 1.);
        s
    }

    #[test]
    fn player_resize_reuses_both_surfaces_and_repaints_every_pixel() {
        let mut s = player();
        let image = s.image.data().as_ptr();
        let background = s.background.data().as_ptr();
        s.image.data_mut().fill(42);
        s.background.data_mut().fill(43);
        for n in (1..=10).chain((0..10).rev()) {
            let (w, h) = (1280 - 16 * n, 840 - 12 * n);
            s.resize_viewport(w as f32, h as f32, 1.);
            assert_eq!((s.image.width(), s.image.height()), (w, h));
            assert_eq!(s.image.data().as_ptr(), image);
            assert_eq!(s.background.data().as_ptr(), background);
            assert_eq!(s.image.data()[0], 0);
            assert_eq!(s.background.data()[0], 43);
        }
        let mut fresh = player();
        s.render(2.);
        fresh.render(2.);
        assert!(s.image.data() == fresh.image.data());
        assert!(s.background.data() == fresh.background.data());
        let bounds = |hit: &Hit| (hit.id, hit.rect);
        assert!(s
            .ui
            .hits
            .iter()
            .map(bounds)
            .eq(fresh.ui.hits.iter().map(bounds)));
    }

    #[test]
    fn gradual_window_growth_reuses_bounded_headroom() {
        let mut s = player();
        s.resize_viewport(1281., 840., 1.);
        let image = s.image.data().as_ptr();
        let background = s.background.data().as_ptr();
        s.resize_viewport(1300., 840., 1.);
        assert_eq!(s.image.data().as_ptr(), image);
        assert_eq!(s.background.data().as_ptr(), background);
        let expected = 1281 * 840 * 4 + 512 * 1024;
        assert_eq!(s.image.take().capacity(), expected);
        assert_eq!(s.background.take().capacity(), expected);
    }

    #[test]
    fn desktop_to_phone_resize_releases_excess_capacity() {
        let mut s = player();
        s.resize_viewport(390., 844., 1.25);
        let height = (s.layout.height * 1.25).ceil() as usize;
        let bytes = 488 * height * 4;
        assert_eq!(s.image.width(), 488);
        assert_eq!(s.image.take().capacity(), bytes);
        assert_eq!(s.background.take().capacity(), bytes);
    }
}
