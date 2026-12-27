//! The studio binds the generic menu to navigation, appearance and catalog entries.
use super::*;
pub const OPEN: Id = 330;
pub const QUERY: Id = 340;
pub const CLOSE: Id = 341;
const FOCUS_TIMER: Id = 1;
const QUIET_HOURS: Id = 2;
const PRESETS_VIEW: Id = 3;
const KEYBOARD_VIEW: Id = 4;
const BROWSE: Id = 5;
const VOLUME: Id = 6;
const MATERIALS: Id = 7;
const STUDIO: Id = 8;
const LIGHT: Id = 9;
const DARK: Id = 10;
const LIQUID: Id = 11;
const GLASS: Id = 12;
const SOLID: Id = 13;
const MIXER: Id = 14;
const DESIGN: Id = 15;
const NIGHT: Id = 16;
const POSTCARDS: Id = 17;
const REEL: Id = 18;
const SYSTEM: Id = 19;
const ACCENT: Id = 20;
const GROUP: Id = 100;
const EXAMPLE: Id = 1000;
const CLOCK: Glyph = Glyph::Custom([
    0x07c, 0x082, 0x111, 0x111, 0x119, 0x101, 0x101, 0x082, 0x07c,
]);
const KEYS_ICON: Glyph = Glyph::Custom([0, 0x1ff, 0x101, 0x155, 0x101, 0x17d, 0x101, 0x1ff, 0]);
const GRID: Glyph = Glyph::Custom([0x1ef, 0x129, 0x129, 0x1ef, 0, 0x1ef, 0x129, 0x129, 0x1ef]);
fn entries() -> Vec<Command> {
    let mut list = vec![
        Command::new(FOCUS_TIMER, "Focus timer", CLOCK, "pomodoro lake countdown"),
        Command::new(
            QUIET_HOURS,
            "Quiet hours",
            Glyph::Moon,
            "night time schedule",
        ),
        Command::new(
            PRESETS_VIEW,
            "Preset editor",
            Glyph::Sine,
            "components motion presets",
        ),
        Command::new(KEYBOARD_VIEW, "Keyboard", KEYS_ICON, "keycaps spring"),
        Command::new(BROWSE, "Component library", GRID, "browse catalog controls"),
        Command::new(
            MIXER,
            "Accent mixer",
            accent::VIAL,
            "color colour hex custom theme hue saturation picker ink",
        ),
        Command::new(
            DESIGN,
            "Theme studio",
            designer::ICON,
            "custom export rust style appearance cabin glass motion",
        ),
        Command::new(
            SYSTEM,
            "Design system",
            designer::ICON,
            "typography size spacing density corners optics playful signal",
        ),
        Command::new(
            NIGHT,
            "Nightfall",
            Glyph::Moon,
            "scene layers settings foundations layout density",
        ),
        Command::new(
            POSTCARDS,
            "Postcards",
            Glyph::Hills,
            "desktop train settings workspace export",
        ),
        Command::new(
            REEL,
            "Reel",
            Glyph::Play,
            "media video clip editor filmstrip timeline audio waveform",
        ),
        Command::new(VOLUME, "Volume", Glyph::Triangle, "sound mute audio"),
        Command::new(
            MATERIALS,
            "Motion study",
            Glyph::Bounce,
            "materials lake comparison",
        ),
        Command::new(STUDIO, "Forma home", Glyph::Hills, "studio spring"),
        Command::new(LIGHT, "Light theme", Glyph::Sunrise, "appearance day mode"),
        Command::new(DARK, "Dark theme", Glyph::Moon, "appearance night mode"),
        Command::new(
            LIQUID,
            "Liquid glass",
            Glyph::Feather,
            "appearance refraction",
        ),
        Command::new(GLASS, "Soft glass", Glyph::Square, "appearance material"),
        Command::new(SOLID, "Solid surfaces", Glyph::Stop, "appearance material"),
    ];
    for (i, (name, _, _)) in PALETTE.iter().enumerate() {
        list.push(Command::new(
            ACCENT + i as Id,
            format!("{name} accent"),
            Glyph::Star,
            "color palette theme",
        ))
    }
    library::commands(&mut list, GROUP, EXAMPLE);
    list
}
pub struct Launcher {
    pub menu: CommandMenu,
    pub bounds: Rect,
    old_focus: Option<Id>,
    age: f32,
    height: Option<Motion>,
    preview: Option<Id>,
    preview_age: f32,
    wheel: f32,
}
impl Studio {
    pub fn commands_open(&self) -> bool {
        self.components.launcher.is_some()
    }
    pub fn toggle_commands(&mut self) {
        if self.commands_open() {
            self.dismiss_commands();
            return;
        }
        if self.reel.visible {
            self.reel.pause();
            self.reel.timeline.cancel()
        }
        if self.components.postcards.visible {
            self.components.postcards.escape(&mut self.ui);
        }
        if self.nightfall.overlay.top().is_some() {
            self.nightfall.overlay.close(&mut self.ui);
        }
        let old_focus = self.ui.focus;
        self.ui.cancel();
        self.picker = false;
        self.components.menu = None;
        self.components.library.overlay = None;
        self.components.launcher = Some(Launcher {
            menu: CommandMenu::new(entries()),
            bounds: Rect::default(),
            old_focus,
            age: 0.,
            height: None,
            preview: None,
            preview_age: 0.,
            wheel: 0.,
        });
        self.ui.focus = Some(QUERY);
        self.ui.hits.clear();
    }
    pub fn dismiss_commands(&mut self) {
        if let Some(cmd) = self.components.launcher.take() {
            self.ui.cancel();
            self.ui.hits.clear();
            self.ui.focus = cmd.old_focus;
        }
    }
    pub fn command_step(&mut self, by: i32) {
        if let Some(cmd) = &mut self.components.launcher {
            cmd.menu.step(by);
        }
    }
    pub fn command_wheel(&mut self, steps: f32) {
        if let Some(cmd) = &mut self.components.launcher {
            cmd.wheel += steps;
            let by = cmd.wheel.trunc() as i32;
            cmd.wheel -= by as f32;
            cmd.menu.scroll(by.clamp(-5, 5));
        }
    }
    pub(super) fn command_action(&mut self, action: Action) {
        if action == Action::Activate(CLOSE) {
            self.dismiss_commands();
            return;
        }
        let Some(cmd) = self.components.launcher.as_mut() else {
            return;
        };
        let Some(key) = cmd.menu.activate(QUERY, action) else {
            self.ui.focus = Some(QUERY);
            return;
        };
        self.dismiss_commands();
        match key {
            SYSTEM => self.show_system(),
            DESIGN => self.show_designer(),
            NIGHT => self.show_nightfall(),
            POSTCARDS => self.show_postcards(),
            REEL => self.show_reel(),
            MIXER => self.show_accent(),
            FOCUS_TIMER => self.show_focus(),
            QUIET_HOURS => self.show_quiet(),
            PRESETS_VIEW => self.show_components(),
            KEYBOARD_VIEW => self.show_keyboard(true),
            BROWSE => self.show_library(0),
            VOLUME => self.show_volume(if cfg!(target_arch = "wasm32") {
                100
            } else {
                255
            }),
            MATERIALS => self.show_materials(),
            STUDIO => self.show_keyboard(false),
            LIGHT | DARK => {
                self.light = key == LIGHT;
                if self.components.accent.visible && self.custom.is_none() {
                    self.sync_accent()
                }
                self.dirty = true
            }
            LIQUID | GLASS => self.set_liquid(key == LIQUID),
            SOLID => self.set_glass(false),
            ACCENT..=26 => self.choose_preset((key - ACCENT) as usize),
            GROUP..EXAMPLE => self.show_library((key - GROUP) as usize),
            EXAMPLE.. => {
                let section = ((key - EXAMPLE) / 10) as usize;
                let index = ((key - EXAMPLE) % 10) as usize;
                self.components.library.reference = false;
                self.show_library(section);
                let top = self
                    .components
                    .library
                    .example_top(self.layout.mobile, index);
                self.scroll = Some((top - 62.).max(0.));
                self.components.library.spotlight = Some(index);
            }
            _ => {}
        }
    }
}
impl Launcher {
    fn advance(&mut self, dt: f32, reduced: bool) {
        let key = self.menu.selected().map_or(0, |item| item.key);
        if self.preview != Some(key) {
            self.preview = Some(key);
            self.preview_age = 0.;
        }
        let delta = if reduced { 2. } else { dt };
        self.age += delta;
        self.preview_age += delta;
    }
    pub(super) fn paint(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        l: Layout,
        viewport: Option<(f32, f32)>,
        dt: f32,
    ) {
        self.advance(dt, ui.reduced);
        let (scroll, h) = viewport.unwrap_or((0., l.height.min(820.)));
        let vh = h.min(l.height);
        let width = (l.width - 28.).min(742.);
        // The query stays put while the lower edge follows the result count.
        let rows = self.menu.match_count().clamp(1, 5) as f32;
        let (target, full) = if width >= 566. {
            ((156. + rows * 57.).max(304.), 441.)
        } else {
            (270. + rows * 53., 535.)
        };
        let full = (vh - 28.).clamp(212., full);
        let spring = self.height.get_or_insert_with(|| Motion::at(target));
        ui.moving |= spring.advance(target, Spring::new(480., 43.), dt, ui.reduced);
        let height = spring.value.clamp(212., full);
        let top = scroll.clamp(0., (l.height - vh).max(0.)) + (vh - full) * 0.43;
        let open = Spring::new(490., 40.).sample(self.age);
        let panel = rect(
            (l.width - width) * 0.5,
            top + (1. - open) * 17.,
            width,
            height,
        );
        ui.hits.clear();
        // Keep the content beneath the sheet discernible without letting
        // small labels and sharp edges compete with the menu.
        backdrop(p, ui.theme, open);
        self.bounds = panel;
        if let Some(art) = ui.command_menu(p, QUERY, panel, &mut self.menu) {
            let selection = self.menu.selected().map(|item| (item.key, item.glyph));
            picture::paint(p, ui.theme, art, selection, self.preview_age);
        }
        ui.moving |= self.age < 0.44 || self.preview_age < 0.64;
    }
}
fn backdrop(p: &mut Canvas, t: Theme, open: f32) {
    let (tone, k) = if t.dark() {
        (0x050509, 0.78)
    } else {
        (0xceced2, 0.65)
    };
    p.scrim(tone, k * open.clamp(0., 1.));
}
mod picture;
