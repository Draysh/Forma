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
// Keep the original seven command slots and Cutroom's existing shortcut.
const ACCENTS: [Id; PALETTE.len()] = [20, 21, 22, 23, 24, 25, 26, 28];
const CUTROOM: Id = 27;
const GROUP: Id = 100;
const EXAMPLE: Id = 1000;
fn entries() -> Vec<Command> {
    let mut list = vec![
        Command::new(
            FOCUS_TIMER,
            "Focus timer",
            Glyph::Clock,
            "pomodoro lake countdown",
        ),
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
        Command::new(KEYBOARD_VIEW, "Keyboard", Glyph::Keyboard, "keycaps spring"),
        Command::new(
            BROWSE,
            "Component library",
            Glyph::Grid,
            "browse catalog controls",
        ),
        Command::new(
            MIXER,
            "Accent mixer",
            Glyph::Swatches,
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
        Command::new(
            CUTROOM,
            "Cutroom",
            Glyph::Scissors,
            "clip workspace edit video monitor",
        ),
        Command::new(VOLUME, "Volume", Glyph::Speaker, "sound mute audio"),
        Command::new(
            MATERIALS,
            "Motion study",
            Glyph::Bounce,
            "materials lake comparison",
        ),
        Command::new(STUDIO, "Moonrise home", Glyph::Hills, "studio spring"),
        Command::new(LIGHT, "Light theme", Glyph::Sun, "appearance day mode"),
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
            ACCENTS[i],
            format!("{name} accent"),
            Glyph::Swatches,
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
    clips: lake::coast::Frames,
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
            self.reel.room.cancel();
            self.reel.room.overlay.close(&mut self.ui);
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
        let mut list = Vec::new();
        if self.reel.visible {
            self.reel.clip_commands(&self.ui, &mut list)
        }
        list.extend(entries());
        if self.ui.moonrise() {
            for entry in &mut list {
                if entry.glyph == Glyph::Feather {
                    entry.glyph = if entry.key == LIQUID {
                        Glyph::Fluid
                    } else {
                        Glyph::Brackets
                    };
                }
            }
        }
        if self.reel.room.visible {
            list.extend((0..reel::COUNT).map(|id| {
                Command::new(reel::CLIP + id, reel::title(id), Glyph::Hills, "open clip")
            }));
        }
        let mut menu = CommandMenu::new(list);
        if self.reel.room.visible {
            menu.prompt = "Search clips and commands…"
        }
        self.components.launcher = Some(Launcher {
            menu,
            bounds: Rect::default(),
            old_focus,
            age: 0.,
            height: None,
            preview: None,
            preview_age: 0.,
            clips: Default::default(),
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
        if let Some(i) = ACCENTS.iter().position(|&id| id == key) {
            self.choose_preset(i);
            return;
        }
        match key {
            CUTROOM => self.show_cutroom(),
            reel::CLIP..=reel::LAST_CLIP if self.reel.room.visible => {
                if self.reel.room.gallery.visible {
                    self.gallery_open(key - reel::CLIP);
                    return;
                }
                self.reel.open_clip(key - reel::CLIP);
                self.ui.focus = Some(reel::PLAY);
                self.scroll = Some(0.);
            }
            600..=699
            | 810..=817
            | reel::cutroom::CINEMA
            | reel::cutroom::GALLERY
            | reel::cutroom::INSPECT
                if self.reel.visible =>
            {
                self.apply(Action::Activate(key))
            }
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
            GROUP..EXAMPLE => self.show_library((key - GROUP) as usize),
            EXAMPLE.. => {
                let section = ((key - EXAMPLE) / 10) as usize;
                let index = ((key - EXAMPLE) % 10) as usize;
                self.components.library.reference = false;
                self.show_library(section);
                let top = if self.ui.moonrise() {
                    self.components.library.moon_top(self.layout.width, index)
                } else {
                    self.components
                        .library
                        .example_top(self.layout.mobile, index)
                };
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
        p.reveal_popup(panel, if ui.moonrise() { open } else { 1. }, |p| {
            if let Some(art) = ui.command_menu(p, QUERY, panel, &mut self.menu) {
                let selection = self.menu.selected().map(|item| (item.key, item.glyph));
                if let Some((key @ reel::CLIP..=reel::LAST_CLIP, _)) = selection {
                    ui.moving |= self.preview_age < 0.6;
                    let w = (art.w - 14.).min((art.h - 14.) * 1.9);
                    if w > 0. {
                        let r = rect(art.cx() - w / 2., art.cy() - w / 3.8, w, w / 1.9);
                        let frame = 91 + (self.preview_age.min(0.6) * reel::FPS as f32) as u32;
                        self.clips.draw(p, r, key - reel::CLIP, frame, 16.);
                    }
                } else if ui.couture() && !selection.is_some_and(|(key, _)| ACCENTS.contains(&key))
                {
                    // Use the full command name here even when a narrow row
                    // needs an ellipsis. Keep color swatches and clip previews.
                    if let Some(item) = self.menu.selected() {
                        ui.moving |= self.preview_age < picture::SETTLE;
                        command_portrait(p, ui.theme, art, item, self.preview_age);
                    } else {
                        p.center(
                            "Try a shorter search",
                            art,
                            16.,
                            FontStyle::Body,
                            ui.theme.secondary,
                        );
                    }
                } else {
                    ui.moving |= self.preview_age < picture::SETTLE;
                    picture::paint(p, ui.theme, art, selection, self.preview_age);
                }
            }
        });
        ui.moving |= self.age < 0.44;
    }
}
fn command_portrait(p: &mut Canvas, t: Theme, art: Rect, item: &Command, age: f32) {
    let duration = (age / picture::SETTLE).clamp(0., 1.);
    let height = (art.h * 0.19).min(35.);
    let width = p.couture_width(&item.label, height).min(art.w - 24.);
    let side = (art.h * 0.29).min(58.);
    let gap = (art.h * 0.1).min(24.);
    let top = art.cy() - (height + side + gap) * 0.5;
    let rise = (1. - duration).powi(3);
    let background = if t.dark() { t.well } else { t.face };
    p.moonrise_glyph(
        item.glyph,
        art.cx(),
        top + side * 0.5 + rise * 3.,
        side * (1. - 0.09 * rise),
        tokens::readable(t.accent, background, tokens::CONTROL_CONTRAST),
    );
    let title = rect(art.cx() - width * 0.5, top + side + gap, width, height);
    p.couture_reveal(title, &item.label, t.ink, t.secondary, duration);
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn couture_results_keep_their_targets_on_reversal_and_reduce_motion() {
        for (w, h) in [(300., 640.), (960., 248.), (1120., 720.)] {
            let mut s = Studio::default();
            s.show_couture_library(0);
            s.resize_viewport(w, h, 1.);
            s.components.library.viewport = Some((0., h));
            s.render(2.);
            s.toggle_commands();
            s.render(2.);
            let first = QUERY + 4;
            let y = s.ui.hit(first).unwrap().rect.y;
            s.command_step(1);
            s.render(0.02);
            s.command_step(-1);
            s.set_os_reduce(true);
            assert!(!s.render(0.02));
            let hit = s.ui.hit(first).unwrap();
            assert_eq!(hit.role, Role::Choice(true));
            assert_eq!(hit.rect.y, y);
            assert!(hit.rect.h >= 40.);
            assert_eq!(s.ui.command_option(first).unwrap().key, FOCUS_TIMER);
        }
    }

    #[test]
    fn all_accent_commands_are_distinct_from_cutroom() {
        let commands = entries();
        for key in ACCENTS.into_iter().chain([CUTROOM]) {
            assert_eq!(commands.iter().filter(|cmd| cmd.key == key).count(), 1);
        }
    }
}
