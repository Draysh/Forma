//! Compact data views and composable toolbars.
use crate::{
    mix, rect, Canvas, ChoiceStyle::*, Controls, FontStyle::*, Id, Item, Rect, Role, Theme,
};
use crate::{tokens, Layer};
impl Controls {
    /// One expandable branch. Indent child rectangles in the caller, keeping
    /// the row hit area fixed even while the chevron turns.
    pub fn tree_branch(&mut self, p: &mut Canvas, id: Id, r: Rect, label: &str, open: bool) {
        if !self.couture() {
            self.disclosure(p, id, r, label, open);
            return;
        }
        let t = self.theme;
        self.register(id, r, label, Role::Dropdown(open));
        self.moonrise_focus(id, r, 9.);
        let hover = self.hover_amount(id);
        let press = self.stroke(id, self.feel.release);
        let progress = self
            .animate(id, 2, u8::from(open) as f32, crate::Spring::new(740., 49.))
            .clamp(0., 1.);
        let bg = mix(t.paper, t.well, (hover + press).min(1.));
        p.round(r, 9., bg);
        let accent = crate::tokens::readable(t.accent, bg, crate::tokens::CONTROL_CONTRAST);
        let (s, c) = (progress * std::f32::consts::FRAC_PI_2).sin_cos();
        let point = |u: f32, v: f32| (r.x + 12. + u * c - v * s, r.cy() + u * s + v * c);
        p.line(
            &[point(-2., -4.), point(2., 0.), point(-2., 4.)],
            1.7,
            t.secondary,
        );
        p.moonrise_glyph(
            crate::Glyph::Folder,
            r.x + 37.,
            r.cy(),
            18. - press,
            mix(t.secondary, accent, progress),
        );
        let size = t.design.label();
        let text = crate::inspector::fit(p, label, r.w - 61., size, Label);
        p.text(&text, r.x + 55., r.cy(), size, Label, t.ink);
    }

    /// Returns button actions at first + column. Rows are in caller-supplied order.
    pub fn table(
        &mut self,
        p: &mut Canvas,
        first: Id,
        r: Rect,
        headers: &[&str],
        rows: &[&[&str]],
        sort: (usize, bool),
    ) {
        if headers.is_empty() {
            return;
        }
        let dy = r.h / (rows.len() + 1) as f32;
        for (i, &header) in headers.iter().enumerate() {
            let b = rect(r.x, r.y, r.w, dy).column(i, headers.len(), 8.);
            let id = first + i as Id;
            self.register(id, b, header, Role::Button);
            let t = self.theme;
            let sorted = i == sort.0;
            let couture = self.couture();
            let (c, age) = if couture {
                self.moonrise_focus(id, b.inset(2.), 6.);
                let hover = self.hover_amount(id);
                let press = self.stroke(id, self.feel.release).max(0.);
                let weight = self.selection_amount(id, sorted);
                let state = if sorted {
                    if sort.1 {
                        -1.
                    } else {
                        1.
                    }
                } else {
                    0.
                };
                let age = self.change_age(id, state);
                let light = 0.085 * weight + hover * 0.05 + press * 0.04;
                if light > 0.001 {
                    p.round(b, 7., mix(t.paper, t.ink, light));
                }
                (mix(t.secondary, t.ink, weight.max(hover)), age)
            } else if sorted {
                (t.accent, 1.)
            } else {
                (mix(t.secondary, t.ink, self.hover_amount(id)), 1.)
            };
            let numeric = self.moonrise()
                && !rows.is_empty()
                && rows
                    .iter()
                    .all(|row| row.get(i).is_some_and(|s| s.parse::<f64>().is_ok()));
            let pad = if couture { (b.w * 0.075).min(9.) } else { 0. };
            let left = b.x + pad;
            let right = b.right()
                - if couture {
                    pad
                } else if i + 1 == headers.len() {
                    0.
                } else {
                    (b.w * 0.15).min(18.)
                };
            // Reserve room for the arrow even before the column is sorted.
            let arrow = 16_f32.min(b.w * 0.24).min(dy * 0.7);
            let size = if couture {
                let room = (right - left - arrow - 2.).max(1.);
                13_f32
                    .min(dy * 0.62)
                    .min(13. * room / p.width(header, 13., Label).max(1.))
            } else if numeric {
                14_f32.min((right - b.x - 18.).max(1.) / p.width(header, 1., Label).max(0.01))
            } else {
                14.
            };
            let head_x = if numeric {
                (right - p.width(header, size, Label)).max(left)
            } else {
                left
            };
            let end = p.text(header, head_x, b.cy(), size, Label, c);
            if i == sort.0 {
                let direction = if sort.1 { "descending" } else { "ascending" };
                self.describe(id, format!("Sorted {direction}"));
                p.glyph(
                    if sort.1 {
                        crate::Glyph::Down
                    } else {
                        crate::Glyph::Up
                    },
                    if couture {
                        if numeric {
                            left + arrow * 0.5
                        } else {
                            right - arrow * 0.5
                        }
                    } else if numeric {
                        head_x - 12.
                    } else {
                        end + 12.
                    },
                    b.cy(),
                    if couture { arrow } else { 16. },
                    if couture {
                        tokens::readable(
                            t.accent,
                            mix(t.paper, t.ink, 0.085),
                            tokens::CONTROL_CONTRAST,
                        )
                    } else {
                        c
                    },
                );
            }
            for (j, row) in rows.iter().enumerate() {
                if let Some(cell) = row.get(i) {
                    let width = if numeric || couture {
                        right - left
                    } else {
                        b.w
                    };
                    let size = if couture { 15_f32.min(dy * 0.68) } else { 15. };
                    let size = size.min(size * width / p.width(cell, size, Body).max(1.));
                    let x = if numeric {
                        (right - p.width(cell, size, Body)).max(left)
                    } else {
                        left
                    };
                    // A wave of ink follows the newly sorted column. The
                    // caller's new order is immediately readable throughout.
                    let ink = if couture && sorted && self.playful() && age < 0.32 {
                        let delay = j as f32 * 0.13 / rows.len() as f32;
                        let pulse = (1. - ((age - delay - 0.06) / 0.12).abs()).max(0.);
                        tokens::readable(
                            mix(t.ink, t.accent, 0.85 * pulse),
                            t.paper,
                            tokens::TEXT_CONTRAST,
                        )
                    } else {
                        t.ink
                    };
                    p.text(cell, x, b.cy() + (j + 1) as f32 * dy, size, Body, ink);
                }
            }
        }
    }

    pub fn toolbar(&mut self, p: &mut Canvas, first: Id, r: Rect, items: &[Item], selected: u64) {
        if self.moonrise() && !items.is_empty() {
            self.moonrise_toolbar(p, first, r, &items[..items.len().min(64)], selected);
            return;
        }
        for (i, &item) in items.iter().take(64).enumerate() {
            self.action_button(
                p,
                first + i as Id,
                r.column(i, items.len(), 6.),
                item,
                false,
                Some(selected & (1 << i) != 0),
            );
        }
    }
    // Each tool keeps its own full-height hit target. A single moving lens
    // follows the pointer and only picks up reflections on contact.
    fn moonrise_toolbar(
        &mut self,
        p: &mut Canvas,
        first: Id,
        r: Rect,
        items: &[Item],
        selected: u64,
    ) {
        let t = self.theme;
        let pad = (r.h * 0.1).min(r.w * 0.04);
        let pitch = (r.w - 2. * pad) / items.len() as f32;
        let mut energy = 0_f32;
        let mut center = 0.;
        let mut touch = [0.; 64];
        let mut pressure = 0_f32;
        for (i, item) in items.iter().enumerate() {
            let id = first + i as Id;
            let b = rect(r.x + pad + pitch * i as f32, r.y, pitch, r.h);
            self.register(id, b, item.label, Role::Choice(selected & (1 << i) != 0));
            self.moonrise_focus(id, b.inset(2.), b.h * 0.5);
            touch[i] = self.stroke(id, self.feel.release);
            pressure = pressure.max(touch[i]);
            let focus = self.hover_amount(id).max(touch[i]).clamp(0., 1.);
            energy += focus;
            center += focus * b.cx();
        }
        p.round(r, r.h / 2., t.well);
        if energy > 0.01 {
            let w = (pitch * 0.90).min(r.h * 1.24);
            let band = rect(center / energy - w / 2., r.y + pad, w, r.h - 2. * pad);
            self.moonrise_face(
                p,
                band,
                band.h * 0.5,
                mix(t.well, t.ink, 0.12 * energy.min(1.)),
                pressure,
            );
        }
        for (i, item) in items.iter().enumerate() {
            let id = first + i as Id;
            let f = self.selection_amount(id, selected & (1 << i) != 0);
            let cx = r.x + pad + pitch * (i as f32 + 0.5);
            let size = (r.h * 0.45).min(pitch * 0.62).min(21.);
            let pull = touch[i];
            let lift = if self.playful() {
                8. * f * (1. - f)
            } else {
                0.
            };
            let face = mix(t.well, t.ink, 0.17 * f);
            if f > 0.01 {
                // Keep selection visible even when the accent is neutral.
                let radius = (size * 0.85).min((r.h - 2. * pad) / 2.);
                p.dot(cx, r.cy(), radius, face);
            }
            self.animated_glyph(
                p,
                id,
                item.glyph,
                cx,
                r.cy() + 1.4 * pull - lift,
                size * (1. - 0.10 * pull),
                crate::tokens::readable(
                    mix(t.ink, t.accent, f),
                    face,
                    crate::tokens::CONTROL_CONTRAST,
                ),
            );
        }
    }
    pub fn weekdays(
        &mut self,
        p: &mut Canvas,
        first: Id,
        r: Rect,
        first_day: usize,
        selected: usize,
    ) {
        for (i, label) in ["M", "T", "W", "T", "F", "S", "S"].iter().enumerate() {
            let b = r.column(i, 7, 3.);
            let number = (first_day + i).to_string();
            p.center(
                label,
                rect(b.x, r.y, b.w, 18.),
                13.,
                Label,
                self.theme.secondary,
            );
            self.choice(
                p,
                first + i as Id,
                rect(b.x, b.y + 25., b.w, b.h - 25.),
                &number,
                i == selected,
                Page,
            );
        }
    }
    pub fn reorder_list(&mut self, p: &mut Canvas, first: Id, r: Rect, items: &[String]) {
        let t = self.theme;
        let h = r.h / items.len().max(1) as f32;
        for (i, s) in items.iter().enumerate() {
            let b = rect(r.x, r.y + i as f32 * h, r.w, h);
            let id = first + i as Id;
            let last = i + 1 == items.len();
            self.register(
                id,
                b,
                &format!("Move {s} {}", if last { "to top" } else { "down" }),
                Role::Button,
            );
            let f = self.hover_amount(id);
            let d = self.stroke(id, self.feel.release);
            if self.moonrise() {
                if f > 0.01 || d > 0.01 {
                    p.round(b.inset(1.), 10., mix(t.paper, t.ink, 0.07 * f + 0.04 * d));
                }
            } else {
                p.surface(
                    b.inset(1.),
                    9.,
                    mix(t.well, t.accent, 0.07 * f),
                    t,
                    Layer::Button,
                );
            }
            let (mut y, mut c) = (b.cy(), mix(t.secondary, t.accent, f));
            if self.couture() {
                self.moonrise_focus(id, b.inset(2.), 8.);
                // The old position sends its release to the destination.
                // Keep all labels and hit areas stable during the handoff.
                let origin = if i == 0 {
                    first + (items.len() - 1) as Id
                } else {
                    id - 1
                };
                let age = self.release_age(origin);
                let flash = if self.playful() {
                    (1. - age / 0.32).max(0.).powi(2)
                } else {
                    0.
                };
                let rank = format!("{:02}", i + 1);
                let height = 13_f32.min(b.h * 0.46);
                let rank_ink = tokens::readable(
                    mix(t.secondary, t.accent, flash),
                    t.paper,
                    tokens::TEXT_CONTRAST,
                );
                p.couture_text(
                    rect(b.x + 9., y - 0.5 * height, 25., height),
                    &rank,
                    rank_ink,
                );
                let size = 15_f32.min(b.h * 0.55);
                let label = p.edit_line(s, size);
                let x = b.x + 42.;
                p.draw_run(&label, x, y, size, t.ink, x..b.right() - 37.);
                c = tokens::readable(c, t.paper, tokens::CONTROL_CONTRAST);
                if !self.reduced {
                    y += if last { -2. } else { 2. } * d;
                }
            } else {
                p.text(s, b.x + 13., b.cy() + 2. * d, 15., Label, t.ink);
            }
            let x = b.right() - 21.;
            if last {
                p.glyph(crate::Glyph::ArrowUp, x, y + 2., 16., c);
                p.round(rect(x - 8., y - 10., 16., 2.), 1., c);
            } else if self.moonrise() {
                p.line(&[(x, y - 6.), (x, y + 6.)], 1.7, c);
                p.line(&[(x - 5., y + 1.), (x, y + 6.), (x + 5., y + 1.)], 1.7, c);
            } else {
                p.glyph(crate::Glyph::Down, x, y, 16., c);
            }
        }
    }
}
impl Canvas<'_> {
    pub fn timeline(&mut self, r: Rect, items: &[&str], current: usize, t: Theme) {
        let dy = r.h / items.len().max(1) as f32;
        for (i, s) in items.iter().enumerate() {
            let cy = r.y + dy * (i as f32 + 0.5);
            let x = r.x + 8.;
            let c = if i <= current { t.accent } else { t.rail };
            if i > 0 {
                self.line(&[(x, cy - dy + 7.), (x, cy - 7.)], 1.7, c)
            }
            if i < current {
                self.glyph(crate::Glyph::Done, x, cy, 16., c)
            } else {
                self.dot(x, cy, if i == current { 5.5 } else { 3.5 }, c);
            }
            self.text(
                s,
                x + 16.,
                cy,
                15.,
                Body,
                if i <= current { t.ink } else { t.secondary },
            );
        }
    }
    pub fn waveform(&mut self, r: Rect, samples: &[f32], progress: f32, t: Theme) {
        let pitch = r.w / samples.len().max(1) as f32;
        let bars = samples.iter().enumerate().map(|(i, &s)| {
            let h = (r.h * s.abs().min(1.)).max(2.);
            let color = if (i as f32) < progress * samples.len() as f32 {
                t.accent
            } else {
                mix(t.rail, t.secondary, 0.55)
            };
            (
                rect(r.x + pitch * i as f32, r.cy() - h / 2., pitch * 0.62, h),
                color,
            )
        });
        self.round_bars(pitch * 0.3, bars);
    }
    pub fn status_row(&mut self, r: Rect, label: &str, detail: &str, t: Theme) {
        self.surface(r, 11., t.well, t, Layer::Field);
        let x = r.right() - 15. - self.width(detail, 14., Label);
        self.text(detail, x, r.cy(), 14., Label, t.accent);
        let size = 16_f32.min(16. * (x - r.x - 26.) / self.width(label, 16., Body).max(1.));
        self.text(label, r.x + 13., r.cy(), size, Body, t.ink);
    }
}

#[test]
fn moonrise_toolbar_keeps_distinct_targets_and_returns_to_rest() {
    use crate::{rgb, Action, Fonts, Glyph, Surface};
    let fonts = Fonts::default();
    let mut image = Surface::new(220, 70).unwrap();
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    ui.theme.glass = true;
    ui.theme.liquid = true;
    let items = [
        Item::new("Undo", Glyph::Undo),
        Item::new("Done", Glyph::Done),
        Item::new("Settings", Glyph::Settings),
    ];
    let mut draw = |ui: &mut Controls, dt| {
        image.fill(rgb(ui.theme.paper));
        let mut p = Canvas {
            pixels: &mut image,
            fonts: &fonts,
            scale: 1.,
        };
        ui.begin(dt);
        ui.toolbar(&mut p, 10, rect(10., 10., 200., 50.), &items, 2);
        ui.finish(&mut p);
        image.data().to_vec()
    };
    let rest = draw(&mut ui, 1.);
    for (i, x) in [46., 110., 174.].into_iter().enumerate() {
        assert_eq!(ui.pointer(1, x, 35.), None);
        assert_ne!(draw(&mut ui, 0.08), rest);
        assert_eq!(ui.pointer(2, x, 35.), Some(Action::Activate(10 + i as Id)));
        ui.pointer(0, 0., 0.);
        assert_eq!(draw(&mut ui, 1.), rest);
        assert!(!ui.moving);
    }
}

#[test]
fn couture_data_keeps_targets_while_sorting_and_reordering() {
    use crate::{Action, Fonts, Surface};
    let fonts = Fonts::default();
    let mut image = Surface::new(240, 240).unwrap();
    let mut ui = Controls::default();
    ui.set_couture(true);
    let mut items = ["Sketch".into(), "Polish".into(), "Ship".into()];
    let mut draw = |ui: &mut Controls, dt, sort, items: &[String]| {
        let mut p = Canvas {
            pixels: &mut image,
            fonts: &fonts,
            scale: 1.,
        };
        ui.begin(dt);
        ui.table(
            &mut p,
            10,
            rect(8., 4., 224., 108.),
            &["Name", "Size (kB)", "State"],
            &[
                &["Orbit", "32", "Ready"],
                &["Lunar", "18", "Draft"],
                &["Astral", "47", "Idle"],
            ],
            sort,
        );
        ui.reorder_list(&mut p, 20, rect(8., 120., 224., 108.), items);
        ui.finish(&mut p);
    };
    draw(&mut ui, 1., (0, false), &items);
    assert_eq!(ui.description(10), Some("Sorted ascending"));
    let target = ui.hit(11).unwrap().rect;
    ui.pointer(1, target.cx(), target.cy());
    assert_eq!(
        ui.pointer(2, target.cx(), target.cy()),
        Some(Action::Activate(11))
    );
    draw(&mut ui, 0.02, (1, true), &items);
    assert_eq!(ui.description(11), Some("Sorted descending"));
    assert_eq!(ui.description(10), None);
    assert_eq!(ui.hit(11).unwrap().rect.cx(), target.cx());
    ui.pointer(1, 180., 210.);
    assert_eq!(ui.pointer(2, 180., 210.), Some(Action::Activate(22)));
    items.rotate_right(1);
    draw(&mut ui, 0.02, (1, true), &items);
    assert_eq!(ui.hit(20).unwrap().label, "Move Ship down");
    ui.pointer(0, 0., 0.);
    draw(&mut ui, 1., (1, true), &items);
    assert!(!ui.moving);
    ui.reduced = true;
    draw(&mut ui, 0.02, (1, false), &items);
    assert_eq!(ui.description(11), Some("Sorted ascending"));
    assert!(!ui.moving);
}
