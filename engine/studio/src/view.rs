use super::*;
use tiny_skia::{FilterQuality, PixmapPaint, Transform};
use FontStyle::*;

fn artwork(p: &mut Canvas, source: &Pixmap, x: f32, y: f32, w: f32, t: Theme) {
    // Flatten the monochrome halftone against the chosen surface once per theme or resize.
    let mut tile = source.clone();
    let fg = t.ink;
    for px in tile.data_mut().chunks_exact_mut(4) {
        let a = px[3] as f32 / 255.;
        let v = px[1] as f32 / 255.;
        let color = if px[2] as i16 - px[1] as i16 > 14 {
            mix(t.paper, t.accent, a)
        } else {
            mix(t.paper, fg, v)
        };
        px.copy_from_slice(&[(color >> 16) as u8, (color >> 8) as u8, color as u8, 255]);
    }
    let factor = w * p.scale / source.width() as f32;
    let tr = Transform::from_scale(factor, factor).post_translate(x * p.scale, y * p.scale);
    p.pixels.draw_pixmap(
        0,
        0,
        tile.as_ref(),
        &PixmapPaint {
            quality: FilterQuality::Bilinear,
            ..Default::default()
        },
        tr,
        None,
    );
}

pub(crate) fn mark(p: &mut Canvas, x: f32, y: f32, size: f32, t: Theme) {
    p.moonrise_bat(rect(x, y, size * 1.25, size), t.accent);
}
fn arrow(p: &mut Canvas, x: f32, y: f32, up: bool, c: Ink) {
    let d = if up { -1. } else { 1. };
    p.line(&[(x, y - d * 7.), (x, y + d * 7.)], 1.9, c);
    p.line(&[(x - 6., y + d), (x, y + d * 7.), (x + 6., y + d)], 1.9, c);
}
impl Studio {
    pub(super) fn paint_background(&mut self) {
        let t = self.ui.theme;
        let l = self.layout;
        let x = l.left;
        let w = l.width;
        let p = &mut Canvas {
            pixels: &mut self.background,
            scale: self.scale,
            fonts: &self.fonts,
        };
        if self.components.moonrise.visible
            || self.ui.moonrise()
                && (self.components.library.visible || self.keyboard || self.components.visible)
                && self.tile.is_none()
        {
            p.pixels.fill(rgb(t.paper));
            return;
        }
        if self.transparent_tile {
            p.pixels.data_mut().fill(0);
            return;
        }
        if self.tile.is_some() {
            let paper = if self.components.library.visible && self.ui.couture() {
                t.paper
            } else if t.dark() {
                0x141419
            } else {
                0xffffff
            };
            p.pixels.fill(rgb(paper));
            return;
        }
        if self.components.accent.visible
            || self.components.postcards.visible
            || self.reel.visible
            || self.nightfall.visible
            || self.quiet.visible
            || self.focus.visible
            || self.volume.is_some()
            || self.keyboard
            || self.materials
            || self.components.visible
        {
            if t.glass {
                glass_light(p, t)
            } else {
                p.pixels.fill(rgb(t.paper))
            }
            return;
        }
        p.pixels.fill(rgb(t.paper));
        let compact = w < 560.;
        let mw = if compact {
            w * 0.82
        } else if w < 640. {
            l.inner * 0.61
        } else {
            l.inner * 0.685
        };
        let top = if compact {
            282.
        } else {
            (l.editor - mw * 0.869) * 0.48 + 12.
        };
        artwork(
            p,
            self.crescent.get_or_init(|| {
                Pixmap::decode_png(include_bytes!("../assets/crescent.png")).unwrap()
            }),
            x + l.inner + mw * 0.06 - mw,
            top,
            mw,
            t,
        );
        let hw = w.min(2000.);
        artwork(
            p,
            self.horizon.get_or_init(|| {
                Pixmap::decode_png(include_bytes!("../assets/horizon.png")).unwrap()
            }),
            (w - hw) / 2.,
            l.footer + 94.,
            hw,
            t,
        );
        let size = if compact {
            (w * 0.19).min(86.)
        } else {
            (l.inner * 0.147).max(70.)
        };
        let cy = if compact { 141. } else { l.editor * 0.427 };
        let size = size.min(l.inner * 0.93 / p.width("Moonrise", 1., Display));
        let end = p.text("Moonrise", x - size * 0.043, cy, size, Display, t.ink);
        let a = size * 0.171;
        p.round(
            rect(end + size * 0.1, cy + size * 0.346 - a, a, a),
            a * 0.5,
            t.accent,
        );
        let sub = if compact {
            (w * 0.051).min(22.)
        } else {
            (l.inner * 0.033).max(18.)
        };
        p.text(
            "UI components for web and desktop.",
            x,
            cy + size * 0.68,
            sub,
            Body,
            mix(t.secondary, t.ink, 0.24),
        );
        let y = l.editor;
        p.text("Motion", x, y + 8., 16., Body, t.secondary);
        p.glyph(Glyph::Right, x + 61., y + 8., 16., t.secondary);
        p.text("Spring", x - 2., y + 54., 50., Display, t.ink);
        p.text(
            "Shortcuts",
            x - 2.,
            l.bench + 26.,
            if l.mobile { 41. } else { 48. },
            Display,
            t.ink,
        );
    }
    pub(super) fn paint_controls(&mut self, dt: f32) {
        let l = self.layout;
        let x = l.left;
        let w = l.width;
        let end = w - x;
        let ui = &mut self.ui;
        let t = ui.theme;
        let p = &mut Canvas {
            pixels: &mut self.image,
            scale: self.scale,
            fonts: &self.fonts,
        };
        if self.components.moonrise.visible {
            let was_moonrise = ui.moonrise();
            ui.set_moonrise(true);
            self.components.moonrise.paint(ui, p, l, self.notice);
            if let Some(cmd) = &mut self.components.launcher {
                cmd.paint(ui, p, l, self.components.library.viewport, dt);
            }
            if self.pointer_focus != ui.focus {
                self.pointer_focus = None;
            }
            ui.finish_with_focus(p, self.pointer_focus.is_none());
            ui.theme = t;
            ui.set_moonrise(was_moonrise);
            return;
        }
        let compact = w < 560.;
        if let Some(i) = self.tile {
            if self.components.accent.visible {
                match i {
                    1 => self.components.accent.shore(ui, p, l, dt),
                    2 => self.components.accent.mixer(ui, p, l, dt),
                    _ => self.components.accent.preview(ui, p, l, dt),
                }
            } else if self.components.library.visible {
                self.components.library.preview(p, ui, l, i, self.notice)
            } else if self.components.visible && i == 1 {
                self.components.shore_checks(ui, p, l);
            } else if self.components.visible {
                self.components
                    .checks(ui, p, l.left, (l.height - 136.) * 0.5, l.inner)
            }
            if self.pointer_focus != ui.focus {
                self.pointer_focus = None;
            }
            ui.finish_with_focus(p, self.pointer_focus.is_none());
            return;
        }
        let mid = if self.components.accent.visible
            || self.components.postcards.visible
            || self.reel.visible
            || self.nightfall.visible
            || self.quiet.visible
            || self.focus.visible
            || self.volume.is_some()
            || compact
            || self.keyboard
            || self.materials
            || self.components.visible
        {
            36.
        } else {
            48.
        };
        let workspace = ui.couture()
            && (self.components.postcards.visible
                || self.reel.visible
                || self.nightfall.visible
                || self.volume.is_some()
                || self.focus.visible
                || self.quiet.visible);
        let editorial = ui.moonrise() && (self.keyboard || self.components.visible);
        if editorial {
            moonrise::header::header(
                p,
                ui,
                l,
                self.components.library.visible,
                self.keyboard,
                self.components.library.browsing,
            );
        } else {
            if self.components.accent.visible
                || self.components.postcards.visible
                || self.reel.visible
                || self.nightfall.visible
                || self.quiet.visible
                || self.focus.visible
                || self.volume.is_some()
            {
                ui.register(
                    HOME,
                    rect(x, mid - 20., 102., 40.),
                    "Component library",
                    Role::Button,
                );
                mark(p, x, mid - 12., 24., t);
                p.text(
                    "Moonrise",
                    x + 35.,
                    mid,
                    16.,
                    if workspace { Label } else { Display },
                    t.ink,
                );
                if self.reel.room.visible && l.inner > 550. {
                    p.glyph(Glyph::Right, x + 116., mid, 12., t.secondary);
                    if self.reel.room.player_layout(l).is_some() {
                        self.reel.player_title(ui, p, l, mid);
                    } else {
                        if reel::Reel::two_panels(l)
                            && !self.reel.room.mixer
                            && !self.reel.room.gallery.visible
                        {
                            self.reel.room.toolbar(ui, p, end, mid)
                        }
                        p.text("Cutroom", x + 135., mid, 17., Label, t.secondary);
                    }
                }
            } else if self.materials {
                mark(p, x, mid - 11., 22., t);
                let small = l.inner < 306.;
                let brand = rect(x, mid - 20., if small { 38. } else { 111. }, 40.);
                ui.register(PANEL, brand, "Moonrise keyboard", Role::Button);
                if !small {
                    p.text(
                        "Moonrise",
                        x + 34.,
                        mid,
                        17.,
                        Display,
                        mix(t.ink, t.accent, ui.hover_amount(PANEL)),
                    );
                }
                if l.inner > 610. {
                    p.text("Interaction study", x + 132., mid, 17., Body, t.secondary);
                }
                let icon_only = l.inner < 396.;
                let pause = !self.study.isolated && !ui.reduced;
                let right = end - if pause { 169. } else { 125. };
                let width = if icon_only { 36. } else { 153. };
                let button = rect(right - width, mid - 20., width, 40.);
                let scene_label = if self.study.isolated {
                    "Show landscape"
                } else {
                    "Hide landscape"
                };
                ui.register(SCENE, button, scene_label, Role::Button);
                let c = mix(t.secondary, t.accent, ui.hover_amount(SCENE));
                p.glyph(
                    Glyph::Hills,
                    button.x + button.w.min(36.) / 2.,
                    mid,
                    20.,
                    if self.study.isolated { c } else { t.accent },
                );
                if !icon_only {
                    p.text(scene_label, button.x + 36., mid, 15., Label, c);
                }
                if pause {
                    let b = rect(end - 167., mid - 20., 40., 40.);
                    ui.register(
                        PAUSE_SCENE,
                        b,
                        if self.study.paused {
                            "Play scene"
                        } else {
                            "Pause scene"
                        },
                        Role::Button,
                    );
                    let c = mix(t.ink, t.accent, ui.hover_amount(PAUSE_SCENE));
                    let icon = if self.study.paused {
                        Glyph::Play
                    } else {
                        Glyph::Pause
                    };
                    ui.animated_glyph(p, PAUSE_SCENE, icon, b.cx(), mid, 18., c);
                }
            } else if self.keyboard {
                let back = rect(x, mid - 20., 80., 40.);
                ui.register(PANEL, back, "Studio", Role::Button);
                let ink = mix(t.secondary, t.ink, ui.hover_amount(PANEL));
                ui.animated_glyph(p, PANEL, Glyph::Left, x + 5., mid, 16., ink);
                p.text("Studio", x + 17., mid, 17., Body, ink);
            } else {
                ui.register(
                    HOME,
                    rect(x, mid - 21., if l.inner < 290. { 42. } else { 130. }, 42.),
                    "Moonrise home",
                    Role::Button,
                );
                mark(p, x, mid - 13., 26., t);
                if l.inner >= 290. {
                    p.text("Moonrise", x + 39., mid, 21., Display, t.ink);
                }
                if !compact && !self.components.visible || self.components.visible && !l.mobile {
                    for (id, offset, label, ww) in [
                        (COMPONENTS, 151., "Components", 106.),
                        (MOTION, 283., "Motion", 62.),
                    ] {
                        let b = rect(x + offset, mid - 22., ww, 44.);
                        ui.register(id, b, label, Role::Button);
                        let h = ui.hover_amount(id);
                        p.center(
                            label,
                            b,
                            17.,
                            Label,
                            mix(
                                if id == COMPONENTS { t.ink } else { t.secondary },
                                t.accent,
                                h,
                            ),
                        );
                    }
                }

                if w >= 735. && !(self.components.visible && l.mobile) {
                    let link = rect(x + 360., mid - 22., 98., 44.);
                    ui.register(PANEL, link, "Keyboard", Role::Button);
                    p.center(
                        "Keyboard",
                        link,
                        17.,
                        Label,
                        mix(t.secondary, t.ink, ui.hover_amount(PANEL)),
                    );
                }
            }
            let used = ui.hits.iter().map(|h| h.rect.right()).fold(x, f32::max);
            let room = end - 120. - used;
            if room >= 32. {
                let wide = room >= 135. && (!workspace || l.inner >= 480.);
                let a = rect(
                    end - 120. - if wide { 131. } else { room.min(46.) },
                    mid - 20.,
                    if wide { 125. } else { room.min(46.) },
                    40.,
                );
                ui.register(commands::OPEN, a, "Open commands", Role::Button);
                let ink = mix(t.secondary, t.accent, ui.hover_amount(commands::OPEN));
                if wide {
                    p.text("Commands", a.x + 33., mid, 15., Label, ink);
                }
                let cx = if wide { a.x + 15. } else { a.cx() };
                ui.animated_glyph(p, commands::OPEN, Glyph::Search, cx, mid, 18., ink);
            }
            let sun = rect(end - 120., mid - 21., 42., 42.);
            ui.register(THEME, sun, "Light theme", Role::Toggle(self.light));
            let h = ui.hover_amount(THEME);
            let c = mix(t.ink, t.accent, h);
            ui.animated_glyph(
                p,
                THEME,
                if self.light { Glyph::Moon } else { Glyph::Sun },
                sun.cx(),
                sun.cy() - if ui.reduced { 0. } else { h * 2. },
                18.,
                c,
            );
            let chip = rect(end - 64., mid - 18., 64., 36.);
            ui.register(COLOR, chip, "Accent color", Role::Button);
            let h = ui.hover_amount(COLOR);
            if workspace {
                p.round(chip, 18., mix(t.well, t.face, h));
            } else {
                p.surface(chip, 18., mix(t.paper, t.well, h), t, Layer::Button);
            }
            if !workspace && !t.glass {
                p.ring(chip, 18., 1., mix(t.edge, t.secondary, h));
            }
            p.dot(end - 45., mid, 7., t.accent);
            ui.animated_glyph(
                p,
                COLOR,
                if self.picker { Glyph::Up } else { Glyph::Down },
                end - 21.,
                mid,
                16.,
                t.ink,
            );
        }
        if self.reel.visible {
            let field = if self.reel.room.gallery.visible {
                &mut self.components.gallery_filter
            } else {
                &mut self.components.file_filter
            };
            self.reel
                .paint(ui, p, l, self.components.library.viewport, dt, field);
        } else if self.components.postcards.visible {
            self.components
                .postcards
                .paint(ui, p, l, self.components.library.viewport, dt);
        } else if self.nightfall.visible {
            self.nightfall
                .paint(ui, p, l, self.components.library.viewport, dt);
        } else if self.designer.visible {
            self.designer
                .paint(ui, p, l, &mut self.components.accent, self.notice, dt);
        } else if self.components.accent.visible {
            self.components.accent.paint(ui, p, l, self.notice, dt)
        } else if self.quiet.visible {
            self.quiet.paint(ui, p, l, self.notice)
        } else if self.focus.visible {
            self.focus.paint(ui, p, l)
        } else if let Some(v) = self.volume {
            mixer::paint(ui, p, l, v, self.notice)
        } else if self.components.library.visible {
            self.components.library.paint(p, ui, l, self.notice)
        } else if self.components.visible {
            self.components.paint(p, ui, l, self.notice)
        } else if self.materials {
            self.study.paint(ui, p, l)
        } else if self.keyboard {
            let width = l.inner;
            let y = if w < 500. { 99. } else { 105. };
            if editorial {
                moonrise::serif::chapter(p, rect(x, y - 24., width - 112., 48.), "Keyboard", t, 1.);
            } else {
                p.text(
                    "Keyboard",
                    x - 1.,
                    y,
                    if w < 343. {
                        29.
                    } else if w < 500. {
                        35.
                    } else {
                        40.
                    },
                    Display,
                    t.ink,
                );
            }
            let link = rect(end - 94., y - 20., 94., 40.);
            ui.register(COMPARE, link, "Compare", Role::Button);
            let c = mix(t.secondary, t.ink, ui.hover_amount(COMPARE));
            p.center("Compare", link.shift(-3., 0.), 16., Label, c);
            p.glyph(Glyph::Right, end - 5., y, 16., c);
            let tray = rect(x, y + 47., width, ((width - 20.) * 0.25 + 15.).min(124.));
            ui.key_row(
                p,
                KEY,
                tray,
                &KEYS,
                KeyStyle {
                    travel: self.travel,
                    backlight: self.backlight,
                    release: self.spring,
                },
            );
            let bar = tray.bottom() + 45.;
            let current = PRESETS.iter().position(|&s| s == self.spring);
            p.text("Return", x, bar, 17., Label, t.ink);
            if current.is_none() {
                p.text("Custom", x + width - 59., bar, 16., Body, t.secondary);
            }
            ui.segments_with_icons(
                p,
                PRESET,
                rect(x, bar + 23., width, 52.),
                &["Soft", "Snappy", "Bouncy"],
                if ui.moonrise() {
                    &[Glyph::Fluid, Glyph::Bolt, Glyph::Bounce]
                } else {
                    &[Glyph::Feather, Glyph::Bolt, Glyph::Bounce]
                },
                current,
            );
            p.text("Press inset", x, bar + 117., 17., Label, t.ink);
            let readout = format!("{:.0} px", self.travel);
            let ink = if ui.dragging(TRAVEL) {
                t.accent
            } else {
                t.secondary
            };
            p.text(
                &readout,
                end - p.width(&readout, 17., Body),
                bar + 117.,
                17.,
                Body,
                ink,
            );
            ui.precise_slider(
                p,
                TRAVEL,
                rect(x, bar + 130., width, 44.),
                "Press inset in pixels",
                (1., 9.),
                self.travel,
            );
            ui.toggle(
                p,
                LIGHTS,
                rect(x, bar + 194., width, 52.),
                if ui.moonrise() { "Key light" } else { "Ripple" },
                self.backlight,
            );
            if self.os_reduce {
                p.text(
                    "Reduced motion on this device",
                    x,
                    bar + 272.,
                    16.,
                    Body,
                    t.secondary,
                );
            } else {
                ui.toggle(
                    p,
                    REDUCE,
                    rect(x, bar + 246., width, 52.),
                    "Reduce motion",
                    ui.reduced,
                );
            }
            let reset = rect(x, bar + 316., 88., 49.);
            ui.register(RESET, reset, "Reset", Role::Button);
            let hover = ui.hover_amount(RESET);
            p.center(
                "Reset",
                reset.shift(
                    -18.,
                    if ui.pressed(RESET) && !ui.reduced {
                        1.
                    } else {
                        0.
                    },
                ),
                17.,
                Label,
                mix(t.secondary, t.ink, hover),
            );
            let label = match self.notice {
                Some((STYLE, true, _)) => "Copied",
                Some((STYLE, false, _)) => "Copy failed",
                _ => "Copy style",
            };
            let copy = rect(end - 146., bar + 316., 146., 49.);
            if ui.couture() {
                let icon = if matches!(self.notice, Some((STYLE, true, _))) {
                    Glyph::Done
                } else {
                    Glyph::Copy
                };
                ui.action_button(p, STYLE, copy, Item::new(label, icon), true, None);
            } else {
                ui.button(p, STYLE, copy, label);
            }
        } else {
            let size = if compact {
                (w * 0.19).min(86.)
            } else {
                (l.inner * 0.147).max(70.)
            };
            let cta = rect(
                x,
                if compact {
                    219.
                } else {
                    l.editor * 0.427 + size * 0.92 + 15.
                },
                if compact { 177. } else { 206. },
                if compact { 48. } else { 55. },
            );
            let release = ui.feel.release;
            let face = ui.keycap(p, EXPLORE, cta, "Try the controls", true, release);
            p.center(
                "Try the controls",
                face.shift(-12., 0.),
                if compact { 16. } else { 18. },
                Label,
                t.on_accent(),
            );
            let ax = face.right() - 25.;
            let ay = face.cy();
            p.line(&[(ax - 7., ay), (ax + 7., ay)], 1.9, t.on_accent());
            p.line(
                &[(ax + 1., ay - 6.), (ax + 7., ay), (ax + 1., ay + 6.)],
                1.9,
                t.on_accent(),
            );
            let y = l.editor;
            let panel = if l.mobile {
                l.inner
            } else {
                (l.inner * 0.36).clamp(295., 390.)
            };
            let selected = PRESETS.iter().position(|&s| s == self.spring);
            ui.segments_with_icons(
                p,
                PRESET,
                rect(x, y + 109., panel, 50.),
                &["Soft", "Snappy", "Bouncy"],
                if ui.moonrise() {
                    &[Glyph::Fluid, Glyph::Bolt, Glyph::Bounce]
                } else {
                    &[Glyph::Feather, Glyph::Bolt, Glyph::Bounce]
                },
                selected,
            );
            for (i, (id, name, value, limits)) in [
                (STIFFNESS, "Stiffness", self.spring.stiffness, (40., 420.)),
                (DAMPING, "Damping", self.spring.damping, (4., 75.)),
            ]
            .into_iter()
            .enumerate()
            {
                let row = y + 198. + i as f32 * 75.;
                p.text(name, x, row, 17., Label, t.ink);
                let n = format!("{value:.0}");
                p.text(
                    &n,
                    x + panel - p.width(&n, 17., Body),
                    row,
                    17.,
                    Body,
                    if ui.dragging(id) {
                        t.accent
                    } else {
                        t.secondary
                    },
                );
                ui.precise_slider(p, id, rect(x, row + 9., panel, 40.), name, limits, value);
            }
            let label = |id, default| match self.notice {
                Some((n, true, _)) if n == id => "Copied",
                Some((n, false, _)) if n == id => "Copy failed",
                _ => default,
            };
            let face = ui.keycap(
                p,
                COPY,
                rect(x, y + 351., 134., 49.),
                "Copy CSS",
                true,
                release,
            );
            p.center(label(COPY, "Copy CSS"), face, 16., Label, t.on_accent());
            let replay = rect(x + 148., y + 351., 108., 49.);
            ui.register(REPLAY, replay, "Replay", Role::Button);
            let hi = ui.hover_amount(REPLAY);
            p.round(replay, 13., mix(t.paper, t.well, hi));
            p.center("Replay", replay.shift(13., 0.), 17., Body, t.ink);
            let (cx, cy) = (replay.x + 20., replay.cy());
            p.glyph(Glyph::Reset, cx, cy, 18., t.ink);
            let graph = if l.mobile {
                rect(x, y + 434., panel, 258.)
            } else {
                rect(x + panel + 42., y + 2., l.inner - panel - 42., 350.)
            };
            plot(
                p,
                ui,
                graph,
                self.spring,
                self.position,
                self.duration,
                self.playing,
            );
            let (kx, kw, ky) = if l.mobile {
                (x, l.inner, l.bench + 89.)
            } else {
                (graph.x, graph.w, l.bench + 24.)
            };
            let side = ((kw - 40.) / 4.).min(118.);
            let gap = if kw < 360. { 6. } else { 9. };
            let width = side * 4. + gap * 3.;
            let start = kx + (kw - width) * 0.5;
            let housing = rect(start - 10., ky - 10., width + 20., side + 20.);
            ui.key_row(
                p,
                KEY,
                housing,
                &KEYS,
                KeyStyle {
                    travel: self.travel,
                    backlight: self.backlight,
                    release: if self.tuned { self.spring } else { release },
                },
            );
            if w < 735. {
                let b = rect(end - 110., l.bench + 6., 110., 42.);
                ui.register(PANEL, b, "Keyboard", Role::Button);
                p.center(
                    "Keyboard",
                    b,
                    16.,
                    Label,
                    mix(t.secondary, t.accent, ui.hover_amount(PANEL)),
                );
            }
            let ty = if l.mobile {
                ky + side + 38.
            } else {
                l.bench + 73.
            };
            ui.toggle(
                p,
                TUNE,
                rect(x, ty, panel, 51.),
                "Use tuned spring",
                self.tuned,
            );
            if self.os_reduce {
                p.text(
                    "Reduced motion on this device",
                    x,
                    ty + 78.,
                    16.,
                    Body,
                    t.secondary,
                );
            } else {
                ui.toggle(
                    p,
                    REDUCE,
                    rect(x, ty + 52., panel, 51.),
                    "Reduce motion",
                    ui.reduced,
                );
            }
            let foot = rect(w / 2. - 99., l.footer, 198., 52.);
            ui.register(RUST, foot, "Copy Rust spring", Role::Button);
            let h = ui.hover_amount(RUST);
            p.center(
                label(RUST, "Copy Rust spring"),
                foot,
                22.,
                Label,
                mix(t.ink, t.accent, h),
            );
            let up = rect(end - 44., l.footer + 4., 44., 44.);
            ui.register(TOP, up, "Back to top", Role::Button);
            let h = ui.hover_amount(TOP);
            let h = if ui.reduced { 0. } else { h };
            arrow(p, up.cx(), up.cy() - h * 3., true, t.secondary);
        }
        let openness = ui.animate(
            COLOR,
            1,
            if self.picker { 1. } else { 0. },
            Spring::new(1089., 51.),
        );
        if self.picker || (editorial && openness > 0.002) {
            let pop = rect(
                (end - 267.).max(8.),
                mid + 29. - 6. * (1. - openness),
                267.,
                if self.components.accent.visible {
                    104.
                } else {
                    146.
                },
            );
            if self.picker {
                ui.hits.retain(|h| {
                    h.rect.bottom() <= pop.y
                        || h.rect.y >= pop.bottom()
                        || h.rect.right() <= pop.x
                        || h.rect.x >= pop.right()
                });
            }
            p.reveal_popup(pop, if editorial { openness } else { 1. }, |p| {
                if !t.glass {
                    p.round(pop.shift(0., 3.), 19., mix(t.paper, 0, 0.45));
                }
                if editorial {
                    moonrise_surface(p, pop, 19., t, openness, 0.95);
                } else {
                    p.surface(pop, 19., t.face, t, Layer::Popup);
                }
                if !t.glass {
                    p.ring(pop, 19., 1., t.edge);
                }
                for (i, (name, dark, light)) in PALETTE.iter().enumerate() {
                    let pitch = (pop.w - 18.) / PALETTE.len() as f32;
                    let spot = rect(pop.x + 9. + pitch * i as f32, pop.y + 11., pitch, 40.);
                    if self.picker {
                        ui.register(
                            SWATCH_IDS[i],
                            spot,
                            name,
                            Role::Choice(self.custom.is_none() && self.color == i),
                        );
                    }
                    p.dot(
                        spot.cx(),
                        spot.cy(),
                        11.,
                        if t.dark() { *dark } else { *light },
                    );
                    if self.custom.is_none() && i == self.color {
                        p.ring(
                            rect(spot.cx() - 14., spot.cy() - 14., 28., 28.),
                            14.,
                            1.3,
                            t.ink,
                        )
                    }
                }
                let mut row = 0;
                for (id, label, glyph, hide) in [
                    (
                        accent::OPEN,
                        "Accent mixer",
                        accent::VIAL,
                        self.components.accent.visible && !self.designer.visible,
                    ),
                    (
                        designer::OPEN,
                        "Theme studio",
                        designer::ICON,
                        self.designer.visible,
                    ),
                ] {
                    if hide {
                        continue;
                    }
                    let b = rect(pop.x + 11., pop.y + 54. + row as f32 * 42., 245., 42.);
                    row += 1;
                    if self.picker {
                        ui.register(id, b, label, Role::Button);
                    }
                    let ink = mix(t.ink, t.accent, ui.hover_amount(id));
                    p.glyph(glyph, b.x + 18., b.cy(), 18., t.accent);
                    p.text(label, b.x + 39., b.cy(), 16., Label, ink);
                    p.glyph(Glyph::Right, b.right() - 14., b.cy(), 16., ink);
                }
            });
        }
        if let Some(cmd) = &mut self.components.launcher {
            cmd.paint(ui, p, l, self.components.library.viewport, dt)
        }
        if self.pointer_focus != ui.focus {
            self.pointer_focus = None;
        }
        ui.finish_with_focus(p, self.pointer_focus.is_none());
    }
}

fn plot(
    p: &mut Canvas,
    ui: &mut Controls,
    r: Rect,
    s: Spring,
    pos: f32,
    duration: f32,
    playing: bool,
) {
    let t = ui.theme;
    let k = s.stiffness;
    let d = s.damping;
    let peak = if d * d >= 4. * k {
        1.
    } else {
        1. + (-std::f32::consts::PI * d / (4. * k - d * d).sqrt()).exp()
    };
    let curve = |f: f32| {
        (
            r.x + 13. + (r.w - 26.) * f,
            r.bottom() - 14. - (r.h - 69.) * s.sample(f * duration) / peak,
        )
    };
    ui.register(
        GRAPH,
        r,
        "Scrub spring curve",
        Role::Slider {
            min: 0.,
            max: (duration * 1000.).round(),
            value: (pos * 1000.).round(),
        },
    );
    let at = pos / duration;
    let gap = (r.w / 49.).clamp(8., 14.);
    let mut distance = gap;
    let mut last = curve(0.);
    for i in 0..=700 {
        let f = i as f32 / 700.;
        let q = curve(f);
        distance += (last.0 - q.0).hypot(last.1 - q.1);
        last = q;
        if distance >= gap {
            distance -= gap;
            p.dot(
                q.0,
                q.1,
                gap * 0.26,
                if f <= at { t.accent } else { t.rail },
            );
        }
    }
    let (a, b) = curve(at);
    p.dot(a, b, 12., t.paper);
    p.dot(a, b, 9.5, t.accent);
    let x = (a + 10.).clamp(r.x + 40., r.right() - 40.);
    let tip = rect(x - 39., b - 51., 78., 32.);
    if !t.glass {
        p.round(tip.shift(0., 2.), 10., mix(t.paper, 0, 0.4));
    }
    p.surface(tip, 10., mix(t.well, t.face, 0.62), t, Layer::Popup);
    if !t.glass {
        p.ring(tip, 10., 0.8, t.edge);
    }
    p.center(&format!("{:.0} ms", pos * 1000.), tip, 14., Label, t.ink);
    let play = rect(r.x, r.bottom() + 4., 38., 41.);
    ui.register(
        PLAY,
        play,
        if playing { "Pause" } else { "Play" },
        Role::Button,
    );
    let y = play.cy();
    let x = play.x + 14.;
    let icon = if playing { Glyph::Pause } else { Glyph::Play };
    ui.animated_glyph(p, PLAY, icon, x, y, 18., t.ink);
    ui.precise_slider(
        p,
        SEEK,
        rect(r.x + 43., y - 21., r.w - 110., 42.),
        "Playback in milliseconds",
        (0., (duration * 1000.).round()),
        (pos * 1000.).round(),
    );
    p.center(
        &format!("{duration:.2} s"),
        rect(r.right() - 54., y - 15., 54., 30.),
        15.,
        Body,
        t.secondary,
    );
}

// A single, low-contrast wash behind the controls. Cached with the page art.
fn glass_light(p: &mut Canvas, t: Theme) {
    let w = p.pixels.width() as usize;
    let h = p.pixels.height() as f32;
    // Project the chosen hue directly. A neutral blue tint turns reds mauve
    // and obscures the differences between adjacent custom colors.
    let from = t.paper.to_be_bytes();
    let to = t.accent.to_be_bytes();
    let luma = to[1] as f32 * 0.22 + to[2] as f32 * 0.70 + to[3] as f32 * 0.08;
    let gain = if t.dark() {
        (48. / luma.max(1.)).min(0.54)
    } else if t.liquid {
        0.32
    } else {
        0.54
    };
    let falloff = |z: f32| 1. / (1. + z * z);
    let cols: Vec<_> = (0..w)
        .map(|i| {
            let x = i as f32 / w as f32;
            (x - 0.64, falloff((x - 0.16) * 5.))
        })
        .collect();
    let draw = |(j, line): (usize, &mut [u8])| {
        let y = j as f32 / h;
        let drift = (y * 5.2).cos();
        let row_main = falloff((y - 0.37) * 3.);
        let row_rim = falloff((y - 0.46) * 4.);
        let row_bounce = falloff((y - 0.66) * 5.);
        let row_focus = falloff((y - 0.395) * 5.);
        let pixel = |i: usize, (x, bounce_x): (f32, f32)| {
            let arc = x - 0.38 * drift;
            let main = falloff(arc * 4.4) * row_main;
            let rim = falloff((arc - 0.065) * 13.) * row_rim;
            let bounce = bounce_x * row_bounce;
            let k = if t.liquid {
                // A slightly tighter source makes refraction visible on dark screens.
                let focus = falloff((arc - 0.09) * 49.) * row_focus;
                gain * (0.012 + 0.19 * main + 0.12 * rim + 0.11 * bounce + 0.12 * focus)
            } else {
                gain * (0.012 + 0.138 * main + 0.06 * rim + 0.065 * bounce)
            };
            let dither =
                (((i as u32 * (1877 + j as u32 * 7) + j as u32 * 913) % 101) as f32) * 0.01;
            let color = |c: usize| (from[c] as f32 * (1. - k) + to[c] as f32 * k + dither) as u8;
            [color(1), color(2), color(3), 255]
        };
        // Give the compiler independent pixels to vectorize. Keep the
        // scalar tail on exactly the same math, including absolute dither coordinates.
        let row = line.as_chunks_mut::<4>().0;
        let (blocks, tail) = row.as_chunks_mut::<8>();
        for (i, (block, cols)) in blocks.iter_mut().zip(cols.as_chunks::<8>().0).enumerate() {
            *block = std::array::from_fn(|k| pixel(i * 8 + k, cols[k]));
        }
        let offset = blocks.len() * 8;
        for (i, v) in tail.iter_mut().enumerate() {
            *v = pixel(offset + i, cols[offset + i]);
        }
    };
    let pixels = p.pixels.data_mut();
    // Large native resizes can repaint over a million pixels per tick.
    // Share a small pool across windows. No workers on the web or small tiles.
    #[cfg(not(target_arch = "wasm32"))]
    if pixels.len() >= 4 * 512 * 1024 {
        use rayon::prelude::*;
        static POOL: std::sync::OnceLock<Option<rayon::ThreadPool>> = std::sync::OnceLock::new();
        if let Some(pool) = POOL.get_or_init(|| {
            let threads = std::thread::available_parallelism().ok()?.get().min(4);
            if threads <= 1 {
                return None;
            }
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .thread_name(|i| format!("forma-light-{i}"))
                .build()
                .ok()
        }) {
            pool.install(|| {
                pixels
                    .par_chunks_exact_mut(w * 4)
                    .enumerate()
                    .with_min_len(16)
                    .for_each(draw)
            });
            return;
        }
    }
    pixels.chunks_exact_mut(w * 4).enumerate().for_each(draw);
}

// Samples from the scalar wash, spanning the block boundary and odd-width tail.
#[test]
fn glass_light_preserves_dither_and_writes_opaque_pixels() {
    let fonts = Fonts::default();
    for (w, h, light, liquid, expected) in [
        (
            391,
            801,
            true,
            false,
            [
                0xf4f4efff, 0xeef3f0ff, 0xedf2f0ff, 0xe6f1f1ff, 0xf3f4efff, 0xf3f4efff,
            ],
        ),
        (
            1061,
            761,
            false,
            true,
            [
                0x080607ff, 0x16070bff, 0x16070bff, 0x23080eff, 0x0c0608ff, 0x0d0709ff,
            ],
        ),
        (
            1061,
            761,
            true,
            true,
            [
                0xf7f3edff, 0xf7ede9ff, 0xf7ede8ff, 0xf8e7e4ff, 0xf7f2ecff, 0xf8f2edff,
            ],
        ),
        (
            391,
            801,
            false,
            false,
            [
                0x060708ff, 0x070b0eff, 0x070b0dff, 0x080f12ff, 0x060809ff, 0x060809ff,
            ],
        ),
    ] {
        let mut pixels = Pixmap::new(w, h).unwrap();
        let mut t = Theme::new(light, if liquid { 0xff1744 } else { 0x22bfff });
        t.paper = if light { 0xf7f5ef } else { 0x060607 };
        t.glass = true;
        t.liquid = liquid;
        glass_light(
            &mut Canvas {
                pixels: &mut pixels,
                scale: 1.,
                fonts: &fonts,
            },
            t,
        );
        let sample = [
            (0, 0),
            (7, h / 2),
            (8, h / 2),
            (w / 2, h / 3),
            (w - 2, h - 2),
            (w - 1, h - 1),
        ]
        .map(|(x, y)| {
            let i = ((y * w + x) * 4) as usize;
            u32::from_be_bytes(pixels.data()[i..i + 4].try_into().unwrap())
        });
        assert_eq!(sample, expected);
        assert!(pixels.data().chunks_exact(4).all(|v| v[3] == 255));
    }
}
