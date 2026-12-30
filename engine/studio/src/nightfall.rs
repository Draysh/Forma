//! A small settings editor. All controls and state management come from forma_engine.
use super::*;
use FontStyle::*;
use Track::Flex;
pub const SCENE: Id = 400;
pub const SAVE: Id = 401;
pub const REVERT: Id = 402;
pub const RESET: Id = 403;
pub const CANCEL: Id = 404;
pub const CONFIRM: Id = 405;
pub const DENSITY: Id = 406;
pub const SWITCH: Id = 410;
pub const LEVEL: Id = 420;
const ITEMS: [(&str, Glyph); 7] = [
    ("Moonlight", Glyph::Moon),
    ("City lights", Glyph::CityLights),
    ("Stars", Glyph::Star),
    ("Clouds", Glyph::Cloud),
    ("Reflections", Glyph::Sine),
    ("Rain", Glyph::Rain),
    ("Fireflies", Glyph::Fireflies),
];
#[derive(Clone, Copy, PartialEq)]
struct LayerSetting {
    enabled: bool,
    level: u8,
}
fn defaults() -> [LayerSetting; 7] {
    let levels = [96, 72, 84, 38, 81, 35, 47];
    std::array::from_fn(|i| LayerSetting {
        enabled: i != 5,
        level: levels[i],
    })
}
pub struct Nightfall {
    pub visible: bool,
    pub list: ScrollArea,
    pub overlay: Overlays,
    dialog: Rect,
    hint: Tooltip,
    layers: Draft<[LayerSetting; 7]>,
    density: Density,
    time: f32,
    age: f32,
    beacon: f32,
    confirmed: bool,
}
impl Default for Nightfall {
    fn default() -> Self {
        Self {
            visible: false,
            list: ScrollArea::default(),
            overlay: Overlays::default(),
            dialog: Rect::default(),
            hint: Tooltip::default(),
            layers: Draft::new(defaults()),
            density: Density::Standard,
            time: 0.,
            age: 0.,
            beacon: 1.,
            confirmed: false,
        }
    }
}
impl Studio {
    pub fn scene_shortcut(&mut self, key: char, shift: bool) -> bool {
        if !self.nightfall.visible
            || self.picker
            || self.commands_open()
            || self.nightfall.overlay.top().is_some()
        {
            return false;
        }
        let pressed = Shortcut {
            key,
            primary: true,
            shift,
        };
        let binding = Shortcut {
            key: 's',
            primary: true,
            shift: false,
        };
        if let Some(action) = self.ui.shortcut_action(pressed, &[(binding, SAVE)]) {
            self.apply(action)
        }
        key.eq_ignore_ascii_case(&binding.key) && !shift
    }
    pub fn show_nightfall(&mut self) {
        self.change_view(false, false, false, false);
        self.nightfall.visible = true;
        self.nightfall.density = self.ui.theme.design.density;
        self.nightfall.age = 0.;
        self.ui.cancel();
        self.ui.focus = None;
        self.scroll = Some(0.);
        self.dirty = true;
        self.playing = false;
        self.picker = false;
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale);
        }
    }
    pub fn scroll_layers(&mut self, x: f32, y: f32, by: f32) -> f32 {
        if self.reel.visible && !self.picker && !self.commands_open() {
            if self.reel.gain_wheel(&self.ui, x, y, by) {
                return 0.;
            }
            return self.reel.wheel(x, y, by);
        }
        if !self.nightfall.visible || self.picker || self.commands_open() {
            return by;
        }
        if self.nightfall.overlay.top().is_some() {
            return 0.;
        }
        if self.nightfall.list.bounds.contains(x, y) {
            self.nightfall.list.scroll(by)
        } else {
            by
        }
    }
    pub(super) fn night_action(&mut self, a: Action) -> bool {
        let n = &mut self.nightfall;
        if n.overlay.top().is_some() {
            if a == Action::Activate(CONFIRM) {
                n.layers.value = defaults();
                n.confirmed = false;
                n.age = 0.;
            }
            if matches!(a, Action::Activate(CANCEL | CONFIRM)) {
                n.overlay.close(&mut self.ui);
            }
            return true;
        }
        match a {
            Action::Activate(id::HOME) => {
                self.show_library(0);
                return true;
            }
            Action::Activate(SCENE) => n.beacon = 0.,
            Action::Activate(SAVE) => {
                n.layers.accept();
                n.confirmed = true;
            }
            Action::Activate(REVERT) => n.layers.revert(),
            Action::Activate(RESET) => {
                self.ui.focus = Some(RESET);
                n.overlay.open(&mut self.ui, RESET, CANCEL);
            }
            Action::Activate(id @ 406..=408) => {
                n.density = [Density::Compact, Density::Standard, Density::Spacious]
                    [(id - DENSITY) as usize];
                self.resize(self.layout.width, self.scale);
                return true;
            }
            Action::Activate(id @ 410..=416) => {
                let layer = &mut n.layers.value[(id - SWITCH) as usize];
                layer.enabled = !layer.enabled;
            }
            Action::Set(id @ 420..=426, v) if v.is_finite() => {
                let layer = &mut n.layers.value[(id - LEVEL) as usize];
                if layer.enabled {
                    layer.level = v.clamp(0., 100.).round() as u8;
                    if let Some(Hit {
                        role: Role::Slider { value, .. },
                        ..
                    }) = self.ui.hits.iter_mut().find(|h| h.id == id)
                    {
                        *value = layer.level as f32;
                    }
                }
            }
            _ => return false,
        }
        if n.layers.dirty() {
            n.confirmed = false;
        }
        n.age = 0.;
        true
    }
}
impl Nightfall {
    /// Each layer stores an integer percentage and a mute bit. Keep muted levels.
    pub fn snapshot(&self) -> u64 {
        self.layers.saved().iter().fold(0, |bits, layer| {
            bits << 8 | u64::from(layer.level) | (u64::from(!layer.enabled) << 7)
        })
    }
    pub fn restore(&mut self, mut bits: u64) -> bool {
        let mut next = defaults();
        for layer in next.iter_mut().rev() {
            let byte = bits as u8;
            if byte & 127 > 100 {
                return false;
            }
            *layer = LayerSetting {
                enabled: byte & 128 == 0,
                level: byte & 127,
            };
            bits >>= 8;
        }
        if bits != 0 {
            return false;
        }
        self.layers = Draft::new(next);
        self.confirmed = false;
        self.age = 0.;
        true
    }

    fn stride(&self) -> f32 {
        self.density.height() + self.density.gap() * 2. + 24.
    }
    pub(super) fn layout(&self, l: &mut Layout, height: f32) {
        l.mobile = l.width < 830.;
        l.inner = if l.mobile {
            (l.width - 40.).min(480.)
        } else {
            (l.width * 0.89).min(1110.)
        };
        l.left = (l.width - l.inner) / 2.;
        l.height = if l.mobile {
            (l.inner * 2. / 3. + 394. + 7. * self.stride()).max(height)
        } else {
            height.max(598.).max(l.inner * 0.33 + 266.)
        };
    }
    pub(super) fn intercept(&mut self, ui: &mut Controls, phase: u8, x: f32, y: f32) -> bool {
        if self.overlay.top().is_some() {
            if phase == 1 && !self.dialog.contains(x, y) {
                self.overlay.close(ui);
                return true;
            }
            return false;
        }
        if self.list.pointer(phase, x, y) {
            ui.cancel_pointer();
            return true;
        }
        false
    }
    pub(super) fn paint(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        l: Layout,
        viewport: Option<(f32, f32)>,
        dt: f32,
    ) {
        let t = ui.theme;
        let small = l.mobile;
        let width = l.inner;
        let top = if small {
            89.
        } else {
            99. + (l.height - 266. - width * 0.33) * 0.46
        };
        let scene_w = if small { width } else { width * 0.495 };
        let art = rect(
            l.left,
            top + if small { 56. } else { 76. },
            scene_w,
            scene_w * 2. / 3.,
        );
        let couture = ui.couture();
        let size = if small { 40. } else { 52. };
        let dirty = self.layers.dirty();
        if couture {
            let cap = if small { 32. } else { 44. };
            p.couture_text(rect(l.left, top, scene_w - 85., cap), "Nightfall", t.ink);
        } else {
            let end = p.text("Nightfall", l.left, top + size * 0.42, size, Display, t.ink);
            p.pixel(end + size * 0.17, top + size * 0.68, size * 0.15, t.accent);
        }
        if !couture || !self.confirmed {
            let label = if dirty { "Edited" } else { "Saved" };
            let label_x = art.right() - p.width(label, 14., Label);
            p.text(label, label_x, top + size * 0.5, 14., Label, t.secondary);
            p.dot(
                label_x - 11.,
                top + size * 0.5,
                3.,
                if dirty { t.accent } else { t.secondary },
            );
        }
        let elapsed = dt.min(2.4 - self.age);
        if ui.reduced {
            self.age = 2.4;
            self.beacon = 1.;
        } else {
            self.age += elapsed;
            self.time += elapsed;
            self.beacon = (self.beacon + dt / 0.61).min(1.);
        }
        ui.moving |= self.age < 2.4;
        let mut values = [0.; 7];
        for (i, v) in values.iter_mut().enumerate() {
            let row = self.layers.value[i];
            let goal = if row.enabled {
                row.level as f32 / 100.
            } else {
                0.
            };
            *v = ui
                .animate(SCENE, i as u8 + 10, goal, ui.feel.glide)
                .clamp(0., 1.);
        }
        ui.register(SCENE, art, "Play rooftop animation", Role::Button);
        let accent = if t.dark() {
            t.accent
        } else {
            mix(t.accent, 0xffffff, 0.42)
        };
        lake::city::draw(p, art, accent, values, self.time, self.beacon);
        let buttons = rect(l.left, art.bottom() + 18., scene_w, 46.);
        let [save, revert, reset] = buttons.row(10., [Flex(1.3), Flex(1.), Flex(1.)]);
        let active = if dirty {
            ControlState::Ready
        } else {
            ControlState::Disabled
        };
        ui.with_state(active, |ui| {
            if couture {
                // Inactive actions retain disabled input semantics. Keep the
                // confirmation sweep alive after the draft has been accepted.
                let muted = ui.theme;
                if self.confirmed {
                    ui.theme = t;
                }
                ui.couture_save(
                    p,
                    SAVE,
                    save,
                    if save.w >= 152. { "Save scene" } else { "Save" },
                    "Saved",
                    self.confirmed,
                );
                ui.theme = muted;
            } else if save.w >= 139. {
                ui.action_button(
                    p,
                    SAVE,
                    save,
                    Item::new("Save scene", Glyph::Done),
                    true,
                    None,
                );
            } else {
                ui.button(p, SAVE, save, "Save");
            }
            if couture && revert.w >= 99. {
                ui.action_button(
                    p,
                    REVERT,
                    revert,
                    Item::new("Revert", Glyph::Undo),
                    false,
                    None,
                );
            } else {
                let face = ui.keycap(p, REVERT, revert, "Revert", false, ui.feel.release);
                p.center("Revert", face, 15., Label, ui.theme.ink);
            }
        });
        if couture && reset.w >= 99. {
            ui.action_button(
                p,
                RESET,
                reset,
                Item::new("Reset", Glyph::Reset),
                false,
                None,
            );
        } else {
            let face = ui.keycap(p, RESET, reset, "Reset", false, ui.feel.release);
            p.center("Reset", face, 15., Label, t.ink);
        }
        let right = if small {
            l.left
        } else {
            l.left + width * if couture { 0.56 } else { 0.59 }
        };
        let col = l.left + width - right;
        let start = if small { buttons.bottom() + 38. } else { top };
        if couture {
            p.text("Layers", right, start + 16., 23., Label, t.ink);
        } else {
            p.text("Layers", right, start + 16., 26., Display, t.ink);
        }
        let count = self.layers.value.iter().filter(|v| v.enabled).count();
        let caption = format!("{count} active");
        p.text(
            &caption,
            right + col - p.width(&caption, 15., Body),
            start + 16.,
            15.,
            Body,
            t.secondary,
        );
        let density = match self.density {
            Density::Compact => 0,
            Density::Standard => 1,
            Density::Spacious => 2,
        };
        ui.segments(
            p,
            DENSITY,
            rect(right, start + 47., col, 45.),
            if col < 306. {
                &["Tight", "Regular", "Airy"]
            } else {
                &["Compact", "Standard", "Spacious"]
            },
            Some(density),
        );
        // Below 430 px the usable slider would shrink to less than
        // 142 px after the label, value, switch, thumb and scroll gutter.
        let inline = couture && !small && col >= 430.;
        let stride = if inline {
            ui.animate(
                DENSITY,
                17,
                [44., 54., 68.][density],
                Spring::new(490., 43.),
            )
        } else if small {
            self.stride()
        } else {
            ui.animate(DENSITY, 17, self.stride(), Spring::new(490., 43.))
        };
        let height = 7. * stride + 8.;
        let r = rect(
            right,
            start + 110.,
            col,
            if small {
                height
            } else {
                buttons.bottom() - start - 110.
            },
        );
        let layers = self.layers.value;
        self.list.edge_fade = 24.;
        self.list.show(ui, p, r, height, |ui, p, body| {
            for (i, (name, icon)) in ITEMS.iter().enumerate() {
                let row = layers[i];
                let id = i as Id;
                let x = body.x + 6.;
                let y = body.y + stride * i as f32 + 4.;
                let width = body.w - 12.;
                let h = 38.;
                let state = if row.enabled {
                    ControlState::Ready
                } else {
                    ControlState::Disabled
                };
                if couture {
                    let cy = y + if inline { stride * 0.5 } else { 19. };
                    let value = if row.enabled {
                        format!("{}%", row.level)
                    } else {
                        "Off".into()
                    };
                    let level_id = LEVEL + id;
                    let focused = ui.dragging(level_id) || ui.focus == Some(level_id);
                    let light = ui
                        .animate(
                            level_id,
                            39,
                            u8::from(focused) as f32,
                            Spring::new(800., 48.),
                        )
                        .clamp(0., 1.);
                    let accent = forma_engine::tokens::readable(
                        t.accent,
                        t.paper,
                        forma_engine::tokens::TEXT_CONTRAST,
                    );
                    let ink = mix(t.secondary, accent, light);
                    p.moonrise_glyph(*icon, x + 10., cy, 18., ink);
                    let label_size =
                        16_f32.min(16. * (width - 145.) / p.width(name, 16., Body).max(1.));
                    p.text(
                        name,
                        x + 31.,
                        cy,
                        label_size,
                        Body,
                        if row.enabled { t.ink } else { t.secondary },
                    );
                    let end = x + width;
                    p.text(
                        &value,
                        end - 66. - p.width(&value, 14., Label),
                        cy,
                        14.,
                        Label,
                        ink,
                    );
                    // The switch always has 24 px travel, including on the
                    // two-line phone layout where the slider sits below it.
                    ui.couture_switch(
                        p,
                        SWITCH + id,
                        rect(end - 49., cy - 19., 49., 38.),
                        name,
                        row.enabled,
                    );
                    if !inline {
                        // The whole label row remains a touch target above
                        // the independent slider on small screens.
                        ui.hits.last_mut().unwrap().rect = rect(x, cy - 19., width, 38.);
                    }
                    let slider = if inline {
                        rect(x + 124., cy - 20., width - 238., 40.)
                    } else {
                        rect(x, y + h, width, (stride - h).min(42.))
                    };
                    ui.with_state(state, |ui| {
                        ui.precise_slider(
                            p,
                            level_id,
                            slider,
                            &format!("{name} intensity"),
                            (0., 100.),
                            row.level as f32,
                        );
                    });
                    continue;
                }
                let c = if row.enabled { t.accent } else { t.secondary };
                ui.animated_glyph(p, SWITCH + id, *icon, x + 10., y + h / 2., 18., c);
                ui.toggle(
                    p,
                    SWITCH + id,
                    rect(x + 29., y, width - 29., h),
                    name,
                    row.enabled,
                );
                let text = if row.enabled {
                    format!("{}%", row.level)
                } else {
                    "Off".into()
                };
                p.text(
                    &text,
                    x + width - 68. - p.width(&text, 14., Body),
                    y + h / 2.,
                    14.,
                    Label,
                    t.secondary,
                );
                ui.with_state(state, |ui| {
                    ui.precise_slider(
                        p,
                        LEVEL + id,
                        rect(x, y + h, width, (stride - h).min(42.)),
                        &format!("{name} intensity"),
                        (0., 100.),
                        row.level as f32,
                    );
                });
            }
        });
        if self.overlay.top().is_none() {
            self.hint.show(
                ui,
                p,
                rect(8., 8., l.width - 16., l.height - 16.),
                &[
                    (SAVE, "Keep these layer settings"),
                    (REVERT, "Restore your saved layers"),
                    (RESET, "Return to the original scene"),
                    (SCENE, "Pulse the tower beacon"),
                ],
            );
        }
        let reveal = if couture {
            ui.animate(
                RESET,
                53,
                u8::from(self.overlay.top().is_some()) as f32,
                Spring::new(740., 49.),
            )
            .clamp(0., 1.)
        } else {
            1.
        };
        if self.overlay.top().is_some() {
            let (y, h) = viewport.unwrap_or((0., l.height));
            self.dialog = rect(0., y, l.width, h).aligned(
                (l.width - 32.).min(360.),
                if couture { 194. } else { 164. },
                Align::Center,
                Align::Center,
            );
            self.overlay.isolate(ui);
            p.scrim(0, 0.52 * reveal);
            p.reveal_popup(self.dialog, reveal, |p| {
                ui.dialog(
                    p,
                    CANCEL,
                    self.dialog,
                    "Reset layers?",
                    "Return all seven layers to defaults.",
                    "Reset",
                )
            });
        }
    }
}

#[test]
fn couture_layers_keep_save_semantics_and_separate_touch_targets() {
    let mut scene = Studio::default();
    scene.ui.set_couture(true);
    scene.show_nightfall();
    scene.set_os_reduce(true);
    for width in [300., 390., 1080., 1280.] {
        scene.resize_viewport(width, 800., 1.);
        scene.render(0.);
        let slider = scene.ui.hit(LEVEL).unwrap().rect;
        let switch = scene.ui.hit(SWITCH).unwrap().rect;
        if width == 1280. {
            assert!(switch.x >= slider.right());
            assert!(scene.ui.hit(LEVEL + 6).unwrap().rect.h >= 38.);
        } else {
            assert!(switch.bottom() <= slider.y + 0.01);
        }
        assert!(!scene.ui.hit(SAVE).unwrap().state.enabled());
    }
    scene.apply(Action::Set(LEVEL, 55.));
    scene.render(0.);
    assert!(scene.ui.hit(SAVE).unwrap().state.enabled());
    scene.apply(Action::Activate(SAVE));
    scene.render(0.);
    assert_eq!(scene.ui.hit(SAVE).unwrap().label, "Saved");
    assert!(!scene.ui.hit(SAVE).unwrap().state.enabled());
    scene.apply(Action::Activate(SWITCH));
    scene.render(0.);
    assert!(scene.ui.hit(SAVE).unwrap().state.enabled());
    assert!(!scene.ui.hit(LEVEL).unwrap().state.enabled());
}

#[test]
fn reset_preserves_focus_without_pointer_rings() {
    let mut scene = Studio::default();
    scene.ui.set_couture(true);
    scene.show_nightfall();
    scene.resize_viewport(1280., 800., 1.);
    scene.render(0.);
    for (action, focus) in [(RESET, CANCEL), (CANCEL, RESET)] {
        let r = scene.ui.hit(action).unwrap().rect;
        scene.pointer(1, r.cx(), r.cy());
        scene.pointer(2, r.cx(), r.cy());
        scene.render(0.02);
        assert_eq!(scene.ui.focus, Some(focus));
        assert_eq!(scene.pointer_focus, Some(focus));
    }
    scene.apply(Action::Activate(RESET));
    scene.render(0.02);
    assert_eq!(scene.ui.focus, Some(CANCEL));
    assert_eq!(scene.pointer_focus, None);
}
