use super::*;
use FontStyle::{Body, Label};

const GLIDE: Spring = Spring::new(280., 29.);
const LIFT: Spring = Spring::new(485., 27.);

fn active(ui: &mut Controls, id: Id) -> f32 {
    ui.animate(
        id,
        8,
        u8::from(ui.pressed(id) || ui.dragging(id)) as f32,
        LIFT,
    )
    .clamp(0., 1.)
}

struct SurfaceStyle {
    bg: Ink,
    ink: Ink,
    muted: Ink,
    tint: Ink,
    light: bool,
    glass: bool,
    body: f32,
    contrast: bool,
}

impl SurfaceStyle {
    fn float(&self, p: &mut Canvas, r: Rect, radius: f32, energy: f32, frost: f32) {
        if self.glass {
            lens::lens(p, r, radius, self.tint, energy, self.light, frost);
        } else {
            p.round(r, radius, mix(self.bg, self.ink, 0.11 + 0.06 * energy));
        }
        if self.contrast {
            p.ring(r, radius, 1.4, self.ink);
        }
    }

    fn toolbar(&self, ui: &mut Controls, p: &mut Canvas, r: Rect, notice: Option<(Id, bool, f32)>) {
        let over = ui.hover.is_some_and(|id| (COPY..=RESET).contains(&id));
        let intensity = ui.animate(COPY, 10, u8::from(over) as f32, GLIDE);
        let index = ui
            .hover
            .filter(|id| (COPY..=RESET).contains(id))
            .unwrap_or(COPY + 1)
            - COPY;
        let follow = ui.animate(COPY, 11, index as f32, Spring::new(580., 37.));
        let step = (r.w - 10.) / 3.;
        let down = [active(ui, COPY), active(ui, EXPORT), active(ui, RESET)];
        let press = down.iter().copied().fold(0., f32::max);
        self.float(
            p,
            r.inset(press * 1.1),
            r.h / 2.,
            intensity * 0.52 + press * 0.48,
            0.16,
        );
        let cx = r.x + 5. + step * (0.5 + follow);
        if intensity > 0.01 {
            let w = (step - 2.) * (0.84 + 0.16 * intensity);
            p.round(
                rect(cx - w / 2., r.y + 5., w, r.h - 10.),
                r.h / 2.,
                mix(self.bg, self.ink, 0.035 + 0.10 * intensity + 0.075 * press),
            );
        }
        for (i, label) in ["Copy profile JSON", "Export profile", "Reset appearance"]
            .iter()
            .enumerate()
        {
            let id = COPY + i as Id;
            let x = r.cx() + (i as f32 - 1.) * step;
            let y = r.cy() + down[i] * 1.6;
            ui.register(id, rect(x - step / 2., r.y, step, r.h), label, Role::Button);
            let scale = 1. - down[i] * 0.13;
            let ok = notice.is_some_and(|(key, ok, _)| key == id && ok && id != EXPORT);
            let c = if ok { self.tint } else { self.ink };
            if ok {
                check(p, x, y, 1., c, 1.);
            } else if id == EXPORT {
                let t = ui.hover_amount(id);
                let a = 8.5 * scale;
                let top = y - a - 2. * t;
                p.line(&[(x, y + 2.), (x, top)], 1.65, c);
                p.line(
                    &[
                        (x - 4. * scale, top + 4.),
                        (x, top),
                        (x + 4. * scale, top + 4.),
                    ],
                    1.65,
                    c,
                );
                p.line(
                    &[
                        (x - a, y + 1.),
                        (x - a, y + a - 2.),
                        (x - a + 1., y + a - 0.4),
                        (x - a + 2., y + a),
                        (x + a - 2., y + a),
                        (x + a - 1., y + a - 0.4),
                        (x + a, y + a - 2.),
                        (x + a, y + 1.),
                    ],
                    1.6,
                    c,
                );
            } else {
                ui.animated_glyph(
                    p,
                    id,
                    if id == COPY {
                        Glyph::Copy
                    } else {
                        Glyph::Reset
                    },
                    x,
                    y,
                    19. * scale,
                    c,
                );
            }
        }
    }

    fn slider(&self, ui: &mut Controls, p: &mut Canvas, r: Rect, size: f32) {
        ui.ribbon_slider(
            p,
            SIZE,
            r,
            "Text size in pixels",
            Continuous {
                min: MIN,
                max: MAX,
                value: size,
                key_step: 1.,
            },
        );
        let contact = active(ui, SIZE);
        let y = r.cy();
        let label_size = self.body * 0.94;
        p.text("Text size", r.x, y - 40., label_size, Body, self.ink);
        let value = format!("{:.0} px", size);
        let s = label_size + contact * 1.5;
        p.text(
            &value,
            r.right() - p.width(&value, s, Body),
            y - 40.,
            s,
            Body,
            mix(self.ink, self.tint, contact),
        );
    }

    fn choices(&self, ui: &mut Controls, p: &mut Canvas, r: Rect, mode: usize, compact: bool) {
        let pos = ui.animate(MODE, 12, mode as f32, Spring::new(350., 26.));
        let step = if compact { r.w / 3. } else { r.h / 3. };
        let s = if compact {
            self.body.min(20.)
        } else {
            (self.body * 1.51).min(r.w / 4.7)
        };
        for (i, &label) in MODES.iter().enumerate() {
            let id = MODE + i as Id;
            let b = if compact {
                rect(r.x + i as f32 * step, r.y, step, r.h)
            } else {
                rect(r.x, r.y + i as f32 * step, r.w, step)
            };
            ui.register(id, b, label, Role::Choice(mode == i));
            let amount = ui.selection_amount(id, mode == i);
            let over = ui.hover_amount(id);
            let press = active(ui, id);
            let color = mix(self.muted, self.ink, amount.max(0.55 * over));
            let font = if amount > 0.55 { Label } else { Body };
            if compact {
                p.center(label, b.shift(0., press * 2.), s, font, color);
            } else {
                p.text(
                    label,
                    b.x + 34. + over * 2.,
                    b.cy() + press * 1.5,
                    s,
                    font,
                    color,
                );
            }
        }
        let motion = (mode as f32 - pos).abs().min(1.);
        let (x, y) = if compact {
            (r.x + step * (pos + 0.5), r.bottom() - 2.)
        } else {
            (r.x + 9., r.y + step * (pos + 0.5))
        };
        let w = 15. + motion * 12.;
        p.round(
            rect(x - w / 2., y - 1., w, 2.),
            1.,
            mix(self.ink, self.tint, motion),
        );
    }

    fn footer(&self, ui: &mut Controls, p: &mut Canvas, r: Rect, remember: bool, saved: bool) {
        let compact = r.w < 360.;
        let s = (self.body * 0.95).min(if compact { 16. } else { r.w / 21. });
        let label = "Use as default";
        let check_width = 38. + p.width(label, ui.theme.design.body(), Body);
        let check_r = rect(r.x, r.y, check_width, 44.);
        ui.checkbox(p, DEFAULT, check_r, label, remember);
        let y = check_r.cy();
        let w = if compact {
            r.w
        } else {
            (r.w * 0.447).max(145.)
        };
        let btn = rect(
            r.right() - w,
            if compact { y + 38. } else { y - 26. },
            w,
            52.,
        );
        let b = ui.keycap(p, APPLY, btn, "Apply changes", true, ui.feel.release);
        let done = ui.animate(APPLY, 1, u8::from(saved) as f32, LIFT);
        let fs = (s + 1.6).min((w - 26.) / p.width("Apply changes", 1., Label));
        if done > 0.45 {
            p.center("Applied", b.shift(12., 0.), fs, Label, self.bg);
            check(
                p,
                b.cx() - p.width("Applied", fs, Label) / 2. - 7.,
                b.cy(),
                0.93,
                self.bg,
                done,
            );
        } else {
            p.center("Apply changes", b, fs, Label, self.bg);
        }
    }
}

fn check(p: &mut Canvas, x: f32, y: f32, s: f32, c: Ink, t: f32) {
    p.moonrise_check(x, y, 18. * s, t, c);
}

impl Moonrise {
    fn style(&self, ui: &mut Controls, l: Layout) -> SurfaceStyle {
        let light = self.light();
        let scheme = ui.animate(MODE, 15, u8::from(light) as f32, Spring::new(280., 32.));
        let high = ui.animate(CONTRAST, 15, u8::from(self.contrast) as f32, GLIDE);
        let bg = mix(
            mix(0x050506, 0xf8f5ef, scheme),
            if light { 0xffffff } else { 0 },
            high,
        );
        let ink = mix(
            mix(0xfffaf3, 0x141216, scheme),
            if light { 0 } else { 0xffffff },
            high,
        );
        let preview = ui
            .hover
            .or(ui.focus)
            .filter(|id| self.menu && (OPTION..OPTION + 8).contains(id));
        let base = PALETTE[preview.map_or(self.accent, |id| (id - OPTION) as usize)];
        let target = if light { base.2 } else { base.1 };
        let mut tint = 0;
        for i in 0..3 {
            let channel = (target >> (8 * i)) & 255;
            // Interpolate emitted light rather than passing through a
            // muddy gray when moving between complementary accents.
            let linear = (channel as f32 / 255.).powi(2);
            let c = ui.animate(ACCENT, 15 + i, linear, GLIDE).max(0.).sqrt();
            tint |= ((c.clamp(0., 1.) * 255.).round() as u32) << (8 * i);
        }
        let size = ui.animate(SIZE, 6, self.size, GLIDE);
        let body = size
            + if l.mobile {
                1.
            } else {
                ((l.inner - 360.) / 36.).clamp(1., 3.6)
            };
        SurfaceStyle {
            bg,
            ink,
            muted: mix(bg, ink, 0.55 + 0.29 * high),
            tint,
            light,
            glass: self.glass,
            body,
            contrast: self.contrast,
        }
    }

    pub(crate) fn paint(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        l: Layout,
        notice: Option<(Id, bool, f32)>,
    ) {
        let style = self.style(ui, l);
        let s = &style;
        // The host restores the caller's theme after painting overlays and
        // keyboard focus, so every control previews the same unsaved palette.
        ui.theme = Theme {
            paper: s.bg,
            ink: s.ink,
            accent: s.tint,
            secondary: s.muted,
            edge: mix(s.bg, s.ink, if s.contrast { 0.66 } else { 0.22 }),
            well: mix(s.bg, s.ink, 0.055),
            face: mix(s.bg, s.ink, 0.118),
            rail: mix(s.bg, s.ink, if s.contrast { 0.43 } else { 0.21 }),
            glass: s.glass,
            liquid: s.glass,
            design: ui.theme.design,
            reflection: ui.theme.reflection,
            ..Theme::new(s.light, s.tint)
        };
        ui.theme.design.text = match self.size.round() as u8 {
            0..=14 => TypeSize::Small,
            17.. => TypeSize::Large,
            _ => TypeSize::Regular,
        };
        p.pixels.fill(rgb(s.bg));
        let (x, w) = (l.left, l.inner);
        let right = x + w;
        let y = (l.height - if l.mobile { 614. } else { 562. }) * 0.5;
        let bar_w = if l.mobile { 126. } else { 156. };
        let bar = rect(right - bar_w, y - 21., bar_w, 42.);
        let head_size = ((w - bar_w - 10.) / 9.8).min(16.3);
        let mut pen = x;
        for ch in "APPEARANCE".chars() {
            pen = p.text(&ch.to_string(), pen, y, head_size, Label, s.ink) + head_size * 0.34;
        }
        s.toolbar(ui, p, bar, notice);
        let title_y = y + if l.mobile { 75. } else { 90. };
        let height = (w * 0.19).min(92.);
        let name = rect(x, title_y - height * 0.5, w, height);
        let editing = ui.focus == Some(NAME);
        let edit = ui
            .animate(NAME, 11, u8::from(editing) as f32, GLIDE)
            .clamp(0., 1.);
        let shrink = height - 31.;
        let offset = if l.mobile { 24. } else { 33. };
        let title_rect = rect(
            x,
            title_y - offset * edit - (height - shrink * edit) / 2.,
            w - if l.mobile { 32. } else { 46. },
            height - shrink * edit,
        );
        serif::title(p, title_rect, self.label(), s.tint);
        if editing {
            ui.inline_input(
                p,
                NAME,
                rect(x, title_y + 4., w, 44.),
                Item::new("Profile name", Glyph::Pencil),
                &mut self.name,
            );
        } else {
            ui.register(NAME, name, "Profile name", Role::Text);
            let hover = ui.hover_amount(NAME);
            p.glyph(
                Glyph::Pencil,
                right - 11.,
                title_y - 2. * hover,
                if l.mobile { 17. } else { 21. },
                mix(s.ink, s.tint, hover),
            );
        }

        let (settings_w, top, mode_r) = if l.mobile {
            (w, y + 219., rect(x, y + 128., w, 55.))
        } else {
            (
                w * 0.497,
                y + 188.,
                rect(x + w * 0.62, y + 170., w * 0.38, 172.),
            )
        };
        let open = ui
            .animate(
                ACCENT,
                10,
                u8::from(self.menu) as f32,
                Spring::new(355., 30.),
            )
            .clamp(0., 1.);
        let anchor = rect(x, top + 14., settings_w, 45.);
        ui.register(
            ACCENT,
            anchor,
            &format!("Accent, {}", PALETTE[self.accent].0),
            Role::Dropdown(self.menu),
        );
        let over = ui.hover_amount(ACCENT);
        let down = active(ui, ACCENT);
        p.text("Accent", x, top, s.body * 0.94, Body, s.ink);
        let chip = rect(x, anchor.cy() - 13., 26., 26.).inset(-1.3 * over + down * 2.);
        p.round(chip, 6., s.tint);
        p.text(
            PALETTE[self.accent].0,
            x + 40.,
            anchor.cy(),
            s.body,
            Body,
            s.ink,
        );
        let arrow = anchor.right() - 13.;
        let dy = 2.8 * (1. - 2. * open);
        let cy = anchor.cy() + down * 2.;
        p.line(
            &[
                (arrow - 6., cy - dy),
                (arrow, cy + dy),
                (arrow + 6., cy - dy),
            ],
            1.9,
            mix(s.ink, s.tint, over),
        );
        ui.toggle(
            p,
            GLASS,
            rect(x, top + 75., settings_w, 48.),
            "Translucency",
            self.glass,
        );
        ui.toggle(
            p,
            CONTRAST,
            rect(x, top + 126., settings_w, 48.),
            "High contrast",
            self.contrast,
        );
        s.choices(ui, p, mode_r, self.mode, l.mobile);

        let slider = rect(x, top + 235., w, 46.);
        s.slider(ui, p, slider, self.size);
        let saved = notice.is_some_and(|(id, ok, _)| id == APPLY && ok);
        s.footer(ui, p, rect(x, top + 315., w, 44.), self.remember, saved);
        if let Some((id, false, _)) = notice {
            let msg = match id {
                APPLY => "Default not saved",
                EXPORT => "Export cancelled",
                _ => "Copy unavailable",
            };
            p.center(msg, rect(x, top + 283., w, 22.), 14., Body, s.ink);
        }
        if open > 0.001 || self.menu {
            self.popover(ui, p, s, anchor, w, open);
        }
    }

    fn popover(
        &self,
        ui: &mut Controls,
        p: &mut Canvas,
        s: &SurfaceStyle,
        anchor: Rect,
        width: f32,
        open: f32,
    ) {
        // Only the open menu participates in hit testing. Keep painting
        // the other rows behind the moving lens for true refraction.
        if self.menu {
            ui.hits.retain(|h| h.id == ACCENT);
        }
        // Bloom from the swatch into the exact space occupied by the
        // settings. The title remains visible as a live color preview.
        let top = anchor.cy() - 56.;
        let h = 42. + 163. * open;
        let w = anchor.w + (width - anchor.w) * open;
        let y = anchor.cy() - 21. - 35. * open;
        let x = anchor.x;
        let panel = rect(x, y, w, h);
        p.reveal_popup(panel, (open * 2.2).min(1.), |p| {
            s.float(p, panel, 21. + open * 4., 4. * open * (1. - open), 0.94);
        });
        let cell = (width - 12.) / 4.;
        for (i, &(name, dark, light)) in PALETTE.iter().enumerate() {
            let id = OPTION + i as Id;
            let col = (i % 4) as f32;
            let row = (i / 4) as f32;
            let b = rect(x + 6. + col * cell, top + 9. + row * 94., cell, 93.);
            if self.menu {
                ui.register(id, b, name, Role::Choice(self.accent == i));
            }
            let reveal = ((open - 0.56 - 0.08 * row - 0.055 * col) / 0.195).clamp(0., 1.);
            let hover = ui.hover_amount(id);
            let down = active(ui, id);
            if reveal <= 0.01 {
                continue;
            }
            let color = if s.light { light } else { dark };
            let base = mix(s.bg, s.ink, 0.115);
            // Animate the visual coordinates with the lens but keep the
            // final hit geometry stable for keyboard and pointer input.
            let cx = x + (b.cx() - x) * w / width;
            let cy = y + (b.cy() - top - 10.) * h / 205. - hover * 2.;
            let a = (17. + 2.8 * hover - 2.6 * down) * reveal * open;
            p.round(
                rect(cx - a, cy - a, 2. * a, 2. * a),
                a * 0.4,
                mix(base, color, reveal),
            );
            if self.accent == i {
                check(p, cx, cy, 1., tokens::readable(0xffffff, color, 3.), reveal);
            }
            let font = if self.accent == i { Label } else { Body };
            p.center(
                name,
                rect(cx - cell / 2., cy + 21. * open, cell, 24.),
                (cell * 0.22).min(16.),
                font,
                mix(base, s.ink, reveal),
            );
        }
    }
}

#[test]
fn appearance_draft_stays_local_to_the_panel() {
    for moonrise in [false, true] {
        let mut scene = Studio::default();
        scene.ui.set_moonrise(moonrise);
        scene.show_moonrise();
        scene.resize_viewport(390., 844., 1.);
        scene.render(1.);
        let original = scene.ui.theme;
        for action in [
            Action::Activate(MODE),
            Action::Activate(GLASS),
            Action::Activate(CONTRAST),
            Action::Set(SIZE, MAX),
        ] {
            scene.apply(action);
            scene.render(1.);
            let theme = scene.ui.theme;
            assert_eq!(scene.ui.moonrise(), moonrise);
            assert_eq!(theme.ink, original.ink);
            assert_eq!(theme.glass, original.glass);
            assert_eq!(theme.design, original.design);
        }
        assert_eq!(scene.ui.hit(CONTRAST).unwrap().role, Role::Toggle(true));
        assert_eq!(scene.ui.hit(GLASS).unwrap().role, Role::Toggle(false));
    }
}
