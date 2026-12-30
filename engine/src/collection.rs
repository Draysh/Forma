//! Composable choices, navigation, and compact form controls.
//! Group controls reserve consecutive IDs, one per option.
use crate::{
    mix, rect, Canvas, Controls, FontStyle::*, Glyph, Id, Ink, Layer, Rect, Role, TextField,
};

// A short ballistic arc. The exact zero outside its interval keeps the
// settled frame pixel-identical, including on fractional-scale screens.
fn hop(age: f32, delay: f32, duration: f32) -> f32 {
    let v = ((age - delay) / duration).clamp(0., 1.);
    4. * v * (1. - v)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChoiceStyle {
    Chip,
    Radio,
    Card,
    Row,
    Tab,
    Page,
}

impl Controls {
    // Shared circular and outlined faces keep their perimeter under pressure.
    // The ink deepens without changing polarity under the label.
    pub(crate) fn moonrise_face(
        &self,
        p: &mut Canvas,
        r: Rect,
        radius: f32,
        base: Ink,
        energy: f32,
    ) {
        let strength = if self.reduced {
            0.
        } else {
            energy.clamp(0., 1.)
        };
        p.round(r, radius, mix(base, self.theme.accent, strength * 0.075));
    }

    pub fn choice(
        &mut self,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        label: &str,
        on: bool,
        style: ChoiceStyle,
    ) {
        use ChoiceStyle::*;
        self.register(id, r, label, Role::Choice(on));
        let t = self.theme;
        let latch = if self.moonrise() {
            crate::Spring::new(990., 50.)
        } else {
            self.feel.latch
        };
        let f = self.animate(id, 2, on as u8 as f32, latch).clamp(0., 1.);
        let h = self.hover_amount(id);
        let down = self.stroke(id, self.feel.release);
        let age = if self.moonrise() || matches!(style, Row | Tab) {
            1.
        } else {
            self.change_age(id, on as u8 as f32)
        };
        let down = if self.reduced { 0. } else { down };
        let a = if self.moonrise() {
            r
        } else {
            r.inset(down * 1.6)
        };
        let accent = mix(t.secondary, t.accent, f);
        let liquid = t.glass && t.liquid;
        let fill = mix(
            t.well,
            t.accent,
            0.07 * h + (if liquid { 0.305 } else { 0.12 }) * f,
        );
        let size = 16_f32.min(16. * (r.w - 10.) / p.width(label, 16., Label).max(1.));
        match style {
            Chip | Page => {
                if self.moonrise() {
                    let chip = style == Chip;
                    let radius = if self.couture() {
                        if chip {
                            r.h * 0.5
                        } else {
                            4.
                        }
                    } else {
                        t.design.radius(11.)
                    };
                    self.moonrise_focus(id, r, radius);
                    let check_size = (r.w - 33.) / p.width(label, 1., Label).max(0.01);
                    let check = chip && check_size >= 12.;
                    let size = if check { size.min(check_size) } else { size };
                    // A fixed silhouette keeps neighbouring filters still.
                    // Narrow chips use polarity alone when a check won't fit.
                    let rest = mix(t.well, t.ink, 0.02 + h * 0.06 + down * 0.035);
                    let selected = if self.couture() {
                        let flash = if on && self.playful() {
                            (1. - f).powi(2)
                        } else {
                            0.
                        };
                        mix(t.ink, t.accent, flash)
                    } else if check {
                        mix(t.well, t.ink, 0.09)
                    } else {
                        t.ink
                    };
                    let bg = if self.couture() && on {
                        selected
                    } else {
                        mix(rest, selected, f)
                    };
                    let ink = crate::tokens::readable(
                        if on && (!check || self.couture()) {
                            t.paper
                        } else {
                            t.ink
                        },
                        bg,
                        4.5,
                    );
                    p.round(r, radius, bg);
                    let caption = r.shift(if check { 10. * f } else { 0. }, 0.);
                    if check && f > 0.01 {
                        let x = caption.cx() - p.width(label, size, Body) * 0.5 - 12.;
                        let mark = crate::tokens::readable(t.accent, bg, 3.);
                        p.moonrise_check(x, caption.cy(), 16., f, mark);
                    }
                    p.center(label, caption, size, Body, ink);
                    return;
                }
                let radius = if style == Page { 10. } else { r.h * 0.5 };
                p.surface(a, radius, fill, t, Layer::Button);
                if f > 0.01 && !liquid {
                    p.ring(a.inset(0.6), radius, 1.2, mix(fill, t.accent, f * 0.6))
                }
                if on && liquid {
                    // A fixed outline also distinguishes selected chips in grayscale.
                    p.ring(
                        a.inset(1.),
                        radius - 1.,
                        1.5,
                        mix(t.secondary, t.accent, 0.55),
                    );
                }
                let bounce = hop(age, 0.03, 0.21) - 0.24 * hop(age, 0.24, 0.12);
                let lift = if on {
                    self.finish.pick(3.2, 2.4, 1.)
                } else {
                    -1.
                };
                // Keep text neutral over tinted glass. The rim carries selection.
                p.center(label, a.shift(0., -lift * bounce), size, Label, t.ink);
            }
            Row | Tab => {
                if style == Row {
                    let bg = mix(t.paper, t.well, (h * 0.65 + f).min(1.));
                    p.round(a, 11., bg);
                    let ink = if self.moonrise() {
                        mix(t.secondary, t.ink, h + f)
                    } else {
                        mix(mix(t.secondary, t.ink, h), t.accent, f)
                    };
                    p.text(label, a.x + 13., a.cy(), size, Label, ink);
                    if self.moonrise() {
                        let mark = crate::tokens::readable(t.accent, bg, 3.);
                        p.moonrise_check(a.right() - 20., a.cy(), 16., f, mark);
                    } else if on {
                        p.glyph(Glyph::Done, a.right() - 20., a.cy(), 16., t.accent)
                    }
                } else if self.moonrise() {
                    if self.couture() && on {
                        let area = rect(a.x + 7., a.y, a.w - 14., a.h);
                        if let Some(bounds) =
                            p.selection_box(area, label, 16.5 * (1. - 0.06 * down))
                        {
                            p.couture_reveal(
                                bounds,
                                label,
                                crate::tokens::readable(t.accent, t.paper, 4.5),
                                t.ink,
                                if self.playful() { f } else { 1. },
                            );
                            return;
                        }
                    }
                    // Weight belongs to the new selection on the very first frame.
                    // Only the word changes ink, even on a fast reversal.
                    let width = p.width(label, 1., Label).max(p.width(label, 1., Body));
                    let size = t.design.label().min((a.w - 6.).max(1.) / width.max(0.01));
                    let ink = if on {
                        let accent = crate::tokens::readable(t.accent, t.paper, 4.5);
                        if self.playful() {
                            mix(accent, t.ink, f)
                        } else {
                            t.ink
                        }
                    } else {
                        mix(t.secondary, t.ink, (h * 0.48).max(f * 0.62))
                    };
                    p.center(label, a, size, if on { Label } else { Body }, ink);
                } else {
                    p.center(
                        label,
                        a.shift(0., -2. - f),
                        size,
                        Label,
                        mix(t.secondary, t.ink, h * 0.6 + f),
                    );
                    let w = (r.w - 12.) * f;
                    p.round(rect(r.cx() - w / 2., r.bottom() - 3., w, 3.), 1.5, t.accent)
                }
            }
            Card | Radio => {
                let x = a.x + if style == Card { 21. } else { 11. };
                let bg = if style == Card {
                    mix(t.well, t.ink, f * 0.04 + h * 0.04 + down * 0.025)
                } else {
                    t.paper
                };
                if style == Card && self.moonrise() {
                    self.moonrise_focus(id, r, 12.);
                    p.round(a, t.design.radius(12.), bg);
                } else if style == Card {
                    p.surface(a, 13., fill, t, Layer::Button);
                    if !t.glass || (f > 0.05 && !liquid) {
                        p.ring(a.inset(0.7), 13., 1.4, mix(t.edge, t.accent, f));
                    }
                }
                let accent = if self.moonrise() {
                    mix(t.secondary, crate::tokens::readable(t.accent, bg, 3.), f)
                } else {
                    accent
                };
                let radius = if self.moonrise() { 9. } else { 9. + h - down };
                p.ring(
                    rect(x - radius, a.cy() - radius, 2. * radius, 2. * radius),
                    radius,
                    1.7,
                    accent,
                );
                let flick = if on {
                    hop(age, 0.055, 0.17) - 0.42 * hop(age, 0.225, 0.135)
                } else {
                    0.
                };
                if self.moonrise() {
                    p.dot(x, a.cy(), 5. * f, accent);
                } else {
                    p.dot(x, a.cy(), (5.5 + 1.5 * flick) * f, t.accent);
                }
                if !self.moonrise()
                    && on
                    && a.h >= 36.
                    && style == Card
                    && (0.06..0.36).contains(&age)
                {
                    let phase = (age - 0.06) / 0.3;
                    let radius = 9. + (2. - phase) * phase * 7.;
                    p.ring(
                        rect(x - radius, a.cy() - radius, 2. * radius, 2. * radius),
                        radius,
                        1.65 * (1. - phase),
                        mix(t.accent, fill, phase),
                    );
                }
                let width = a.right() - x - 26.;
                p.text(
                    label,
                    x + 19.,
                    a.cy(),
                    16_f32.min(16. * width / p.width(label, 16., Body).max(1.)),
                    Body,
                    t.ink,
                );
            }
        }
    }

    pub fn choices(
        &mut self,
        p: &mut Canvas,
        first: Id,
        r: Rect,
        labels: &[&str],
        selected: usize,
        style: ChoiceStyle,
    ) {
        let gap = if self.moonrise() && style == ChoiceStyle::Tab {
            0.
        } else {
            8.
        };
        for (i, label) in labels.iter().enumerate() {
            self.choice(
                p,
                first + i as Id,
                r.column(i, labels.len(), gap),
                label,
                selected == i,
                style,
            )
        }
    }

    /// The five rating buttons preview the hovered value without committing it.
    pub fn rating(&mut self, p: &mut Canvas, first: Id, r: Rect, value: usize) {
        let t = self.theme;
        let value = value.min(5);
        let age = if self.moonrise() && !(self.couture() && self.playful()) {
            1.
        } else {
            self.change_age(first, value as f32)
        };
        let preview = self
            .hover
            .filter(|i| (first..first + 5).contains(i))
            .map(|i| (i - first + 1) as usize);
        for i in 0..5 {
            let id = first + i as Id;
            let a = r.column(i, 5, 0.);
            self.register(
                id,
                a,
                &format!("{} out of 5", i + 1),
                Role::Choice(i + 1 == value),
            );
            self.describe(id, format!("Rating {value} of 5"));
            let h = self.hover_amount(id);
            let d = self.stroke(id, self.feel.release);
            let on = i < preview.unwrap_or(value);
            let f = self.animate(
                id,
                2,
                on as u8 as f32,
                crate::Spring::new(700. - i as f32 * 68., 32.),
            );
            // The chosen star takes the first bow. The ripple travels back
            // through the lit stars even when hover already filled them all.
            let distance = value.saturating_sub(i + 1) as f32;
            let delay = distance * 0.045;
            let ripple = if i < value && on {
                (1. - 0.13 * distance) * hop(age, delay, 0.23)
            } else {
                0.
            };
            let lift = if self.reduced {
                0.
            } else if self.moonrise() {
                1.5 * (h - d)
            } else {
                4. * h + (8. * (f * (1. - f)).abs()).max(ripple * self.finish.pick(8., 6., 4.))
                    - 2. * d
            };
            let y = a.cy() - lift;
            if self.moonrise() {
                self.moonrise_focus(id, a.inset(4.), a.h * 0.5);
            }
            let c = mix(mix(t.rail, t.accent, f), t.ink, 0.40 * ripple);
            p.glyph(Glyph::Star, a.cx(), y, 27., c);
        }
    }
    pub fn swatches(
        &mut self,
        p: &mut Canvas,
        first: Id,
        r: Rect,
        colors: &[(&str, Ink)],
        selected: usize,
    ) {
        for (i, &(name, ink)) in colors.iter().enumerate() {
            let id = first + i as Id;
            let a = r.column(i, colors.len(), 0.);
            self.register(id, a, name, Role::Choice(i == selected));
            let h = self.hover_amount(id);
            let d = self.stroke(id, self.feel.release);
            let f = self.animate(id, 2, (i == selected) as u8 as f32, self.feel.glide);
            let s = a.w.min(a.h).min(44.) * 0.39;
            if self.moonrise() {
                let f = f.clamp(0., 1.);
                let radius = s;
                let chip = rect(a.cx() - radius, a.cy() - radius, 2. * radius, 2. * radius);
                self.moonrise_focus(id, chip, radius * 0.4);
                p.round(chip, self.theme.design.radius(radius * 0.4), ink);
                if f > 0.01 {
                    let mark = crate::tokens::readable(0xffffff, ink, 4.5);
                    p.moonrise_check(a.cx(), a.cy(), radius * 1.12, f, mark);
                }
                continue;
            }
            p.dot(a.cx(), a.cy(), s - 2. * f + 1.4 * h - d * 2., ink);
            if f > 0.01 {
                let b = s + 1.5;
                p.ring(
                    rect(a.cx() - b, a.cy() - b, 2. * b, 2. * b),
                    b,
                    1.7,
                    mix(self.theme.paper, self.theme.ink, f),
                )
            }
        }
    }

    pub fn aspect_ratios(
        &mut self,
        p: &mut Canvas,
        first: Id,
        r: Rect,
        ratios: &[(u8, u8)],
        selected: usize,
    ) {
        for (i, &(x, y)) in ratios.iter().enumerate() {
            let (id, t) = (first + i as Id, self.theme);
            let a = r.column(i, ratios.len(), 8.);
            let label = format!("{x}:{y}");
            self.register(id, a, &label, Role::Choice(i == selected));
            let f = self.animate(id, 2, (i == selected) as u8 as f32, self.feel.glide);
            let h = self.hover_amount(id);
            let d = self.stroke(id, self.feel.release);
            let c = mix(t.secondary, t.accent, f);
            if self.moonrise() {
                p.round(
                    a,
                    t.design.radius(12.),
                    mix(t.well, t.ink, 0.05 * f + 0.04 * h + 0.025 * d),
                );
            } else {
                p.surface(
                    a.inset(d * 1.8),
                    13.,
                    mix(
                        t.well,
                        t.accent,
                        f * (if t.glass && t.liquid { 0.30 } else { 0.14 }) + h * 0.055,
                    ),
                    t,
                    Layer::Button,
                );
            }
            // A linked lens/focus motion. The long side settles a few frames
            // before the short one. The final aperture is the exact ratio.
            let (age, travel) = if self.moonrise() {
                (1., 0.)
            } else {
                (
                    self.change_age(id, (i == selected) as u8 as f32),
                    2. * h - d * 3.,
                )
            };
            let unit = (a.w.min(51.) - 18. + travel) / x.max(y).max(1) as f32;
            let open = |delay| {
                if i == selected {
                    1. + 0.13 * hop(age, delay, 0.22) - 0.04 * hop(age, delay + 0.22, 0.14)
                } else {
                    1.
                }
            };
            let (w, h) = (
                x as f32 * unit * open(if x >= y { 0. } else { 0.047 }),
                y as f32 * unit * open(if y >= x { 0. } else { 0.047 }),
            );
            p.ring(
                rect(a.cx() - w / 2., a.cy() - 10. - h / 2., w, h),
                3.,
                1.8,
                c,
            );
            p.center(
                &label,
                a.shift(0., a.h / 2. - 17.),
                14.,
                Label,
                mix(t.secondary, t.ink, f),
            );
        }
    }

    /// File selection and closing are independent actions, at id and id+1.
    pub fn document_tab(&mut self, p: &mut Canvas, id: Id, r: Rect, name: &str, selected: bool) {
        let t = self.theme;
        let close = rect(r.right() - 36., r.y, 36., r.h);
        let tab = rect(r.x, r.y, r.w - 36., r.h);
        self.register(id, tab, name, Role::Choice(selected));
        let f = self
            .animate(id, 2, selected as u8 as f32, self.feel.glide)
            .clamp(0., 1.);
        let h = self.hover_amount(id);
        if self.moonrise() {
            let down = self.stroke(id, self.feel.release);
            p.round(
                r,
                t.design.radius(10.),
                mix(t.paper, t.well, f + 0.5 * h + down * 0.15),
            );
        } else {
            p.surface(
                r,
                12.,
                mix(t.well, t.accent, 0.17 * f + 0.06 * h),
                t,
                Layer::Button,
            );
        }
        let size = 15_f32.min(15. * (tab.w - 8.).max(1.) / p.width(name, 15., Label).max(1.));
        let ink = if self.moonrise() {
            mix(t.secondary, t.ink, f + h)
        } else {
            t.ink
        };
        let title = tab.shift(3., 0.);
        p.center(name, title, size, Label, ink);
        if !self.moonrise() && f > 0.01 {
            p.round(
                rect(tab.cx() + 3. - 10. * f, tab.bottom() - 6., 20. * f, 2.),
                1.,
                t.accent,
            )
        }
        self.register(id + 1, close, &format!("Close {name}"), Role::Button);
        let over = self.hover_amount(id + 1);
        let press = self.stroke(id + 1, self.feel.release);
        self.animated_glyph(
            p,
            id + 1,
            Glyph::Close,
            close.cx(),
            close.cy() + press * 2.,
            16.,
            mix(t.secondary, t.ink, over),
        );
    }

    /// Directional browsing at first and first+1, with a persistent position.
    pub fn pager(&mut self, p: &mut Canvas, first: Id, r: Rect, label: &str, display: &str) {
        let t = self.theme;
        p.center(display, r, 17., Label, t.ink);
        for (i, (verb, g)) in [("Previous", Glyph::Left), ("Next", Glyph::Right)]
            .into_iter()
            .enumerate()
        {
            let a = rect(if i == 0 { r.x } else { r.right() - r.h }, r.y, r.h, r.h);
            let id = first + i as Id;
            self.icon_button(p, id, a, crate::Item::new(&format!("{verb} {label}"), g));
            self.describe(id, display);
        }
    }

    pub fn stepper(&mut self, p: &mut Canvas, first: Id, r: Rect, label: &str, display: &str) {
        let t = self.theme;
        if self.moonrise() {
            p.round(r, r.h * 0.5, t.well);
        } else {
            p.surface(r, 13., t.well, t, Layer::Field);
        }
        p.center(display, r, 18., Label, t.ink);
        for (i, word) in ["Decrease", "Increase"].iter().enumerate() {
            let a = rect(if i == 0 { r.x } else { r.right() - r.h }, r.y, r.h, r.h);
            let id = first + i as Id;
            let b = self.keycap(
                p,
                id,
                a.inset(4.),
                &format!("{word} {label}"),
                false,
                self.feel.release,
            );
            let (x, y) = (b.cx(), b.cy());
            p.line(&[(x - 6., y), (x + 6., y)], 2., t.ink);
            if i == 1 {
                p.line(&[(x, y - 6.), (x, y + 6.)], 2., t.ink)
            }
        }
    }

    /// One edit buffer and one tab stop across every cell.
    pub fn code_input(
        &mut self,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        label: &str,
        field: &mut TextField,
    ) {
        self.register(id, r, label, Role::Text);
        let n = field.limit().min(64);
        let t = self.theme;
        let (a, b) = field.selection();
        let active = self.focus == Some(id);
        field.stops.clear();
        let mut chars = field.value.chars();
        for i in 0..n {
            let cell = r.column(i, n, 6.);
            field.stops.push(cell.x - r.x);
            let current = active && i == field.caret.min(n - 1);
            let f = self.animate(id, 10 + i as u8, current as u8 as f32, self.feel.latch);
            let fill = mix(
                t.well,
                t.accent,
                if active && (a..b).contains(&i) {
                    0.22
                } else {
                    0.
                },
            );
            if self.moonrise() {
                let f = f.clamp(0., 1.);
                // Only the actual insertion point gets a rim, even when
                // paste or fast typing advances through several columns.
                let shine = if current { 4. * f * (1. - f) } else { 0. };
                self.moonrise_face(p, cell, 10., fill, shine);
            } else {
                p.surface(cell, 10., fill, t, Layer::Field);
            }
            let focus = if self.moonrise() {
                current as u8 as f32
            } else {
                f
            };
            if !t.glass || focus > 0.05 {
                p.ring(
                    cell.inset(1.2),
                    9.,
                    1.6 + focus * 0.8,
                    mix(t.well, t.accent, focus),
                );
            }
            if let Some(ch) = chars.next() {
                p.center(&ch.to_string(), cell, 22., Label, t.ink)
            } else if focus > 0.5 {
                p.round(rect(cell.cx() - 1., cell.cy() - 10., 2., 20.), 1., t.accent)
            }
        }
        field.stops.push(r.w);
    }
    pub fn disclosure(&mut self, p: &mut Canvas, id: Id, r: Rect, label: &str, open: bool) {
        self.register(id, r, label, Role::Dropdown(open));
        let t = self.theme;
        let f = self.animate(id, 2, open as u8 as f32, self.feel.glide);
        let h = self.hover_amount(id);
        let d = self.stroke(id, self.feel.release);
        if self.moonrise() {
            self.moonrise_face(p, r.inset(d), 12., mix(t.paper, t.well, h + f), d);
        } else {
            p.surface(
                r.inset(d),
                12.,
                mix(t.well, t.accent, h * 0.065),
                t,
                Layer::Button,
            );
        }
        p.text(label, r.x + 16., r.cy(), 16., Label, t.ink);
        let (x, y) = (r.right() - 23., r.cy());
        let dy = 2.5 * (1. - 2. * f);
        p.line(
            &[(x - 5., y - dy), (x, y + dy), (x + 5., y - dy)],
            1.9,
            if self.couture() {
                mix(
                    t.secondary,
                    crate::tokens::readable(t.accent, t.well, 3.),
                    f,
                )
            } else {
                t.secondary
            },
        );
    }
}
impl Rect {
    pub fn column(self, index: usize, count: usize, gap: f32) -> Self {
        let w = (self.w + gap) / count.max(1) as f32;
        rect(self.x + index as f32 * w, self.y, w - gap, self.h)
    }
}
impl Controls {
    /// Modal body with dismiss and primary actions. Hosts restrict focus to the modal.
    pub fn dialog(
        &mut self,
        p: &mut Canvas,
        first: Id,
        r: Rect,
        title: &str,
        detail: &str,
        confirm: &str,
    ) {
        let t = self.theme;
        if self.couture() {
            let pad = (r.w * 0.065).clamp(12., 22.);
            let width = r.w - pad * 2.;
            let surface = mix(t.paper, t.ink, 0.073);
            p.round(r, 16., surface);
            let header_scale = ((r.h - 46. - pad) / 126.).clamp(0.5, 1.);
            p.couture_text(
                rect(
                    r.x + pad,
                    r.y + 28. * header_scale,
                    width,
                    29. * header_scale,
                ),
                title,
                t.ink,
            );

            // A wrapped explanation stays at reading size on a narrow sheet.
            let body = crate::tokens::readable(t.secondary, surface, 4.5);
            let mut lines = (detail, "");
            if header_scale > 0.9 && p.width(detail, 16., Body) > width {
                if let Some((i, _)) = detail
                    .match_indices(char::is_whitespace)
                    .take_while(|(i, _)| p.width(&detail[..*i], 16., Body) <= width)
                    .last()
                {
                    lines = (&detail[..i], detail[i..].trim_start());
                }
            }
            let size = 16.
                * (width
                    / p.width(lines.0, 16., Body)
                        .max(p.width(lines.1, 16., Body))
                        .max(1.))
                .min(1.);
            p.text(
                lines.0,
                r.x + pad,
                r.y + 83. * header_scale,
                size,
                Body,
                body,
            );
            if !lines.1.is_empty() {
                p.text(
                    lines.1,
                    r.x + pad,
                    r.y + 104. * header_scale,
                    size,
                    Body,
                    body,
                );
            }

            // Keep the action on the same axis as its explanation. Reserve
            // the high-contrast face for the one action that changes data.
            let actions = rect(r.x + pad, r.bottom() - 46. - pad, width, 46.);
            let action_width = ((width - 10.) * 0.5)
                .max(p.width(confirm, 16., Label) + 24.)
                .min((width - 10.) * 0.61);
            let cancel = rect(actions.x, actions.y, width - 10. - action_width, actions.h);
            self.register(first, cancel, "Cancel", Role::Button);
            self.moonrise_focus(first, cancel, 9.);
            let hover = self.hover_amount(first);
            let press = self.stroke(first, self.feel.release);
            p.round(
                cancel,
                9.,
                mix(surface, t.ink, 0.075 * hover + 0.05 * press),
            );
            p.center("Cancel", cancel, 16., Label, t.ink);
            let action = rect(
                actions.right() - action_width,
                actions.y,
                action_width,
                actions.h,
            );
            let id = first + 1;
            self.register(id, action, confirm, Role::Button);
            self.moonrise_focus(id, action, 0.);
            let h = self.hover_amount(id);
            let press = self.stroke(id, self.feel.release).clamp(0., 1.);
            let face = action.inset(if self.reduced { 0. } else { 1.5 * press });
            p.round(face, 0., mix(t.ink, t.accent, 0.06 * h + 0.18 * press));
            let w = p.width(confirm, 16., Label).max(1.);
            if w + 48. <= action.w {
                p.text(
                    confirm,
                    action.cx() - (w + 23.) / 2.,
                    action.cy(),
                    16.,
                    Label,
                    t.paper,
                );
                let travel = if self.reduced {
                    0.
                } else {
                    2. * h + 2. * press
                };
                p.glyph(
                    Glyph::ArrowRight,
                    action.cx() + (w + 7.) / 2. + travel,
                    action.cy(),
                    16.,
                    t.paper,
                );
            } else {
                p.center(
                    confirm,
                    action,
                    (16. * (action.w - 10.) / w).min(16.),
                    Label,
                    t.paper,
                );
            }
            for id in [first, first + 1] {
                self.describe(id, format!("{title} {detail}"));
            }
            return;
        }
        if self.moonrise() {
            crate::moonrise::surface(p, r, 20., t, 0., 0.95);
        } else {
            p.surface(r, 20., t.well, t, Layer::Popup);
        }
        if !t.glass {
            p.ring(r.inset(0.6), 20., 1., t.edge);
        }
        p.text(title, r.x + 20., r.y + 38., 21., Display, t.ink);
        let size = 16_f32.min(16. * (r.w - 40.) / p.width(detail, 16., Body).max(1.));
        p.text(detail, r.x + 20., r.y + 76., size, Body, t.secondary);
        let a = rect(r.x + 16., r.bottom() - 62., r.w - 32., 46.);
        let b = self.keycap(
            p,
            first,
            a.column(0, 2, 8.),
            "Cancel",
            false,
            self.feel.release,
        );
        p.center("Cancel", b, 16., Label, t.ink);
        let face = self.keycap(
            p,
            first + 1,
            a.column(1, 2, 8.),
            confirm,
            true,
            self.feel.release,
        );
        let size = t
            .design
            .label()
            .min(16. * (face.w - 12.) / p.width(confirm, 16., Label).max(1.));
        p.center(
            confirm,
            face,
            size,
            Label,
            if self.moonrise() {
                t.paper
            } else {
                t.on_accent()
            },
        );
        self.describe(first, format!("{title} {detail}"));
    }
}

/// Month geometry is supplied by the owning date model. Weeks start on Monday.
pub struct Month<'a> {
    pub label: &'a str,
    pub first_weekday: usize,
    pub days: usize,
}
impl Controls {
    pub fn calendar(
        &mut self,
        p: &mut Canvas,
        first: Id,
        r: Rect,
        month: Month,
        selection: (usize, usize),
    ) {
        let t = self.theme;
        let offset = month.first_weekday % 7;
        let count = month.days.min(31);
        let rows = (offset + count).div_ceil(7).max(1);
        let dy = (r.h - 55.) / rows as f32;
        if self.couture() {
            // Leave room for the host's adjacent month steppers.
            p.couture_text(
                rect(r.x, r.y, (r.w - 84.).max(r.w * 0.5), 22.),
                month.label,
                t.ink,
            );
        } else {
            p.text(month.label, r.x, r.y + 10., 16., Label, t.secondary);
        }
        let weekdays = if self.couture() && r.w >= 200. {
            ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
        } else {
            ["M", "T", "W", "T", "F", "S", "S"]
        };
        for (i, s) in weekdays.iter().enumerate() {
            p.center(
                s,
                rect(r.x, r.y + 26., r.w, 24.).column(i, 7, 0.),
                13.,
                Label,
                t.secondary,
            );
        }
        // A single continuous wash per week avoids hairline seams where
        // fractional day columns meet. The endpoints sit over the wash.
        let diameter = (dy.min(r.w / 7.) - 3.).clamp(1., 32.);
        let endpoint = crate::tokens::readable(t.accent, t.paper, 3.);
        let band = mix(t.paper, endpoint, 0.20);
        if self.couture() && selection.0 < selection.1 {
            for week in 0..rows {
                let first_day = (week * 7 + 1)
                    .saturating_sub(offset)
                    .max(selection.0)
                    .max(1);
                let last_day = ((week + 1) * 7 - offset).min(selection.1).min(count);
                if first_day > last_day {
                    continue;
                }
                let x = |day| r.x + (((day + offset - 1) % 7) as f32 + 0.5) * r.w / 7.;
                let left = if first_day == selection.0 {
                    x(first_day) - diameter / 2.
                } else {
                    r.x
                };
                let right = if last_day == selection.1 {
                    x(last_day) + diameter / 2.
                } else {
                    r.right()
                };
                let y = r.y + 55. + dy * (week as f32 + 0.5);
                p.round(
                    rect(left, y - diameter / 2., right - left, diameter),
                    diameter / 2.,
                    band,
                );
            }
        }
        for i in 0..count {
            let col = (offset + i) % 7;
            let row = (offset + i) / 7;
            let b = rect(r.x, r.y + 55. + dy * row as f32, r.w, dy).column(col, 7, 0.);
            let id = first + i as Id;
            let day = i + 1;
            let on = day == selection.0 || day == selection.1;
            let range = (selection.0..=selection.1).contains(&day);
            self.register(
                id,
                b,
                &format!("{day} {}", month.label),
                Role::Choice(on || range),
            );
            if selection.0 != selection.1 && on {
                self.describe(
                    id,
                    if day == selection.0 {
                        "Range start"
                    } else {
                        "Range end"
                    },
                );
            }
            let h = self.hover_amount(id);
            if self.couture() {
                let f = self.selection_amount(id, on);
                let press = self.stroke(id, self.feel.release).clamp(0., 1.);
                let radius = diameter * 0.5;
                self.moonrise_focus(
                    id,
                    rect(b.cx() - radius, b.cy() - radius, diameter, diameter),
                    radius,
                );
                let base = if range && selection.0 < selection.1 {
                    band
                } else {
                    t.paper
                };
                let mut fill = mix(base, t.ink, 0.11 * h + 0.08 * press);
                // Strike at full contrast, then cool from ivory to the accent.
                if on {
                    fill = mix(endpoint, t.ink, (1. - f).powi(2));
                }
                if on || h + press > 0.001 {
                    let inset = if self.reduced { 0. } else { press * 1.5 };
                    p.dot(b.cx(), b.cy(), (radius - inset).max(0.5), fill);
                }
                let ink = crate::tokens::readable(if on { t.paper } else { t.ink }, fill, 4.5);
                p.center(&day.to_string(), b, 14., if on { Label } else { Body }, ink);
                continue;
            }
            let f = self.animate(id, 2, on as u8 as f32, self.feel.glide);
            if self.moonrise() {
                let f = f.clamp(0., 1.);
                let press = self.stroke(id, self.feel.release);
                let range_mix = self.selection_amount(id, range && selection.0 != selection.1);
                let height = (b.w.min(dy) - 3.).max(1.);
                let wash = mix(t.paper, t.accent, 0.245 * range_mix);
                if range_mix > 0.01 {
                    let start = if day == selection.0 { b.cx() } else { b.x };
                    let end = if day == selection.1 {
                        b.cx()
                    } else {
                        b.right()
                    };
                    let band = height * 0.78;
                    p.round(rect(start, b.cy() - band / 2., end - start, band), 0., wash);
                }
                let mut ink = t.ink;
                if h + f + press > 0.01 {
                    let radius = height * 0.5;
                    let disc = rect(b.cx() - radius, b.cy() - radius, 2. * radius, 2. * radius);
                    let bg = mix(mix(wash, t.ink, h * 0.11), t.accent, f);
                    self.moonrise_face(p, disc, radius, bg, press);
                    ink = crate::tokens::readable(if on { t.paper } else { t.ink }, bg, 4.5);
                }
                p.center(&day.to_string(), b, 14., if on { Label } else { Body }, ink);
                continue;
            }
            if range && selection.0 != selection.1 {
                let x = if day == selection.0 { b.cx() } else { b.x };
                let right = if day == selection.1 {
                    b.cx()
                } else {
                    b.right()
                };
                p.round(
                    rect(x, b.y + 1., right - x, dy - 2.),
                    0.,
                    mix(t.paper, t.accent, 0.16),
                )
            }
            if h + f > 0.01 {
                p.dot(
                    b.cx(),
                    b.cy(),
                    (b.w.min(dy) * 0.47) * (0.8 + 0.2 * f),
                    mix(mix(t.paper, t.well, h), t.accent, f),
                )
            }
            p.center(&day.to_string(), b, 14., Label, mix(t.ink, t.paper, f))
        }
    }

    pub fn checklist(&mut self, p: &mut Canvas, first: Id, r: Rect, labels: &[&str], checked: u64) {
        if labels.is_empty() {
            return;
        }
        let h = r.h / labels.len() as f32;
        for (i, &label) in labels.iter().take(64).enumerate() {
            self.checkbox(
                p,
                first + i as Id,
                rect(r.x, r.y + h * i as f32, r.w, h),
                label,
                checked & (1 << i) != 0,
            );
        }
    }
    pub fn steps(&mut self, p: &mut Canvas, first: Id, r: Rect, labels: &[&str], active: usize) {
        let t = self.theme;
        for (i, label) in labels.iter().enumerate() {
            let b = r.column(i, labels.len(), 0.);
            let id = first + i as Id;
            self.register(id, b, label, Role::Choice(i == active));
            self.describe(
                id,
                format!(
                    "Step {} of {}. Current step {}",
                    i + 1,
                    labels.len(),
                    active + 1
                ),
            );
            let f = self.animate(id, 2, (i <= active) as u8 as f32, self.feel.glide);
            let c = mix(t.secondary, t.accent, f);
            if i > 0 {
                p.line(
                    &[(b.cx() - b.w + 16., r.y + 17.), (b.cx() - 16., r.y + 17.)],
                    2.,
                    c,
                )
            }
            let top = rect(b.x, r.y, b.w, 34.);
            let radius = 13. + self.hover_amount(id);
            if self.moonrise() {
                let down = self.stroke(id, self.feel.release);
                let selected = self.selection_amount(id, i == active);
                let radius = 13.;
                let circle = rect(
                    top.cx() - radius,
                    top.cy() - radius,
                    2. * radius,
                    2. * radius,
                );
                let fill = mix(t.well, t.accent, selected);
                self.moonrise_face(p, circle, radius, fill, down);
                if i < active {
                    p.moonrise_check(
                        top.cx(),
                        top.cy(),
                        17.,
                        1.,
                        crate::tokens::readable(t.accent, fill, 3.),
                    );
                } else {
                    p.center(
                        &(i + 1).to_string(),
                        top,
                        14.,
                        Label,
                        crate::tokens::readable(t.ink, fill, 4.5),
                    );
                }
            } else {
                p.dot(b.cx(), r.y + 17., radius, c);
                if i < active {
                    p.glyph(Glyph::Done, top.cx(), top.cy(), 15., t.paper)
                } else {
                    p.center(&(i + 1).to_string(), top, 14., Label, t.paper)
                }
            }
            p.center(
                label,
                top.shift(0., 36.),
                14.,
                Body,
                mix(t.secondary, t.ink, 0.3 + 0.7 * f),
            );
        }
    }
}

/// Gregorian month with Monday-based coordinates, without a platform clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct YearMonth(i32);
impl YearMonth {
    pub fn new(year: i32, month: u8) -> Option<Self> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
            return None;
        }
        Some(Self((year - 1) * 12 + i32::from(month) - 1))
    }
    pub fn offset(self, months: i32) -> Self {
        Self(self.0.saturating_add(months).clamp(0, 9999 * 12 - 1))
    }
    pub fn year(self) -> i32 {
        self.0 / 12 + 1
    }
    pub fn number(self) -> usize {
        (self.0 % 12 + 1) as usize
    }
    pub fn days(self) -> usize {
        let y = self.year();
        match self.number() {
            4 | 6 | 9 | 11 => 30,
            2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
            2 => 28,
            _ => 31,
        }
    }
    pub fn first_weekday(self) -> usize {
        // January 1 of year 1 was a Monday in the proleptic Gregorian calendar.
        let y = (self.year() - 1) as usize;
        let mut days = y * 365 + y / 4 - y / 100 + y / 400;
        for i in 1..self.number() {
            days += self.offset(-(i as i32)).days()
        }
        days % 7
    }
    pub fn label(self) -> String {
        let name = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ][self.number() - 1];
        format!("{name} {}", self.year())
    }
}

#[test]
fn moonrise_code_keeps_one_active_cell_during_fast_input() {
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    ui.theme.glass = true;
    ui.theme.liquid = true;
    ui.focus = Some(1);
    let mut field = TextField::new("", 6);
    let fonts = crate::Fonts::default();
    let mut image = crate::Surface::new(300, 52).unwrap();
    let mut borders = |ui: &mut Controls, field: &mut TextField, dt: f32| {
        image.fill(crate::rgb(ui.theme.paper));
        let mut p = Canvas {
            pixels: &mut image,
            fonts: &fonts,
            scale: 1.,
        };
        ui.begin(dt);
        ui.code_input(&mut p, 1, rect(0., 0., 300., 52.), "Code", field);
        ui.finish(&mut p);
        // Same position on the straight upper edge of each 45 px cell.
        std::array::from_fn::<_, 6, _>(|i| image.pixels()[300 + 22 + 51 * i])
    };
    let initial = borders(&mut ui, &mut field, 1.);
    assert_ne!(initial[0], initial[1]);
    for digit in ["1", "4", "28", "57"] {
        field.replace(digit);
        let sample = borders(&mut ui, &mut field, 1. / 120.);
        for (i, pixel) in sample.into_iter().enumerate() {
            assert_eq!(pixel, initial[usize::from(i != field.caret.min(5))]);
        }
    }
}

#[test]
fn moonrise_tabs_select_by_weight_and_settle_without_a_rule() {
    check_tab_selection(false);
}

#[test]
fn couture_tabs_hold_targets_and_settle_without_a_rule() {
    check_tab_selection(true);
}

#[cfg(test)]
fn check_tab_selection(couture: bool) {
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    ui.set_couture(couture);
    let fonts = crate::Fonts::default();
    let mut image = crate::Surface::new(300, 52).unwrap();
    let mut frame = |ui: &mut Controls, selected, dt| {
        image.fill(crate::rgb(ui.theme.paper));
        let mut p = Canvas {
            pixels: &mut image,
            fonts: &fonts,
            scale: 1.,
        };
        ui.begin(dt);
        ui.choices(
            &mut p,
            1,
            rect(0., 0., 300., 52.),
            &["Inbox", "Saved", "Sent"],
            selected,
            ChoiceStyle::Tab,
        );
        ui.finish(&mut p);
        let paper = image.pixels()[0];
        assert!(image.pixels()[300 * 46..].iter().all(|px| *px == paper));
        for id in 1..=3 {
            let hit = ui.hit(id).unwrap();
            assert_eq!(hit.role, Role::Choice(id as usize == selected + 1));
            assert_eq!(hit.rect.w, 100.);
        }
        image.pixels().to_vec()
    };
    let initial = frame(&mut ui, 0, 1.);
    let moving = frame(&mut ui, 2, 0.06);
    let reversed = frame(&mut ui, 0, 0.015);
    assert!(moving != initial && reversed != moving);
    assert!(frame(&mut ui, 0, 1.) == initial);
    assert!(!ui.moving);
    ui.reduced = true;
    let sent = frame(&mut ui, 2, 0.);
    assert!(sent != moving && sent == frame(&mut ui, 2, 1.));
    assert!(frame(&mut ui, 0, 0.) == initial);
    assert!(!ui.moving);
    // Keep the selected word identifiable even with identical foreground inks.
    ui.theme.secondary = ui.theme.ink;
    ui.theme.accent = ui.theme.ink;
    assert!(frame(&mut ui, 0, 0.) != frame(&mut ui, 2, 0.));
}

#[test]
fn couture_calendar_range_wraps_across_weeks_and_settles() {
    let mut ui = Controls::default();
    ui.set_couture(true);
    let fonts = crate::Fonts::default();
    let mut image = crate::Surface::new(241, 210).unwrap();
    let mut frame = |ui: &mut Controls, selection, dt| {
        image.fill(crate::rgb(ui.theme.paper));
        let mut p = Canvas {
            pixels: &mut image,
            fonts: &fonts,
            scale: 1.,
        };
        ui.begin(dt);
        ui.calendar(
            &mut p,
            1,
            rect(0., 0., 241., 210.),
            Month {
                label: "August 2026",
                first_weekday: 5,
                days: 31,
            },
            selection,
        );
        ui.finish(&mut p);
        for id in 1..=31 {
            let item = ui.hit(id).unwrap();
            assert_eq!(
                item.role,
                Role::Choice((selection.0..=selection.1).contains(&(id as usize)))
            );
            assert!(item.rect.bottom() <= 210.01);
        }
        image.pixels().to_vec()
    };
    let initial = frame(&mut ui, (1, 4), 0.);
    assert_eq!(ui.description(1), Some("Range start"));
    assert_eq!(ui.description(4), Some("Range end"));
    let change = frame(&mut ui, (28, 31), 0.015);
    let settled = frame(&mut ui, (28, 31), 1.);
    assert_ne!(change, settled);
    assert!(!ui.moving);
    ui.reduced = true;
    assert_eq!(initial, frame(&mut ui, (1, 4), 0.));
    assert!(!ui.moving);
}
