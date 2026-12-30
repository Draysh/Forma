//! Type-led choices and percentage range for the Couture presentation.
use super::*;
use crate::{tokens, Continuous};

impl Controls {
    /// Display a single selection in Moonrise Display. Reserve one consecutive
    /// ID per option. Labels and pointer targets stay at fixed centers.
    pub fn couture_modes(
        &mut self,
        p: &mut Canvas,
        first: Id,
        r: Rect,
        labels: &[&str],
        chosen: usize,
    ) {
        if labels.is_empty() || r.h <= 0. || r.w < labels.len() as f32 * 8. {
            return;
        }
        let t = self.theme;
        let accent = tokens::readable(t.accent, t.paper, tokens::TEXT_CONTRAST);
        let slot = r.w / labels.len() as f32;
        let room = slot - (slot * 0.18).min(20.);
        let scale = (r.h / 76.).min(1.);
        for (i, &label) in labels.iter().enumerate() {
            let id = first + i as Id;
            let on = i == chosen;
            let cell = rect(r.x + i as f32 * slot, r.y, slot, r.h);
            self.register(id, cell, label, Role::Choice(on));
            self.moonrise_focus(id, cell.inset(2.), 6.);
            let weight = self.selection_amount(id, on);
            let hover = self.hover_amount(id);
            let press = self.stroke(id, Spring::new(1024., 64.)).clamp(0., 1.);
            let age = self.change_age(id, u8::from(on) as f32);
            let energy = (1. - age / MotionTokens::WAVE).clamp(0., 1.);
            let squeeze = if self.reduced { 0. } else { 0.085 * press };
            let cap = 20.
                * (r.h / 60.).min(1.)
                * (1. - squeeze - 0.15 * energy.powi(6)
                    + 0.085 * (energy * std::f32::consts::PI).sin() * energy);
            let area = rect(cell.cx() - room / 2., cell.y, room, cell.h);
            if on {
                if let Some(bounds) = p.selection_box(area, label, cap) {
                    p.couture_text(bounds, label, mix(accent, t.ink, energy.powi(4)));
                    continue;
                }
            }
            let size = 20. * scale;
            let fit = (room / p.width(label, size, Body).max(0.01)).min(1.);
            p.center(
                label,
                cell,
                size * fit,
                if on { Label } else { Body },
                if on {
                    accent
                } else {
                    mix(t.secondary, t.ink, weight.max(hover * 0.68))
                },
            );
        }
    }

    /// Show a percentage above a continuous slider. The host can place a
    /// caption in the upper left. Pointer edits keep fractional precision,
    /// while keyboard nudges move one percentage point.
    pub fn couture_intensity(&mut self, p: &mut Canvas, id: Id, r: Rect, label: &str, value: f32) {
        if r.w < 44. || r.h < 44. || !value.is_finite() {
            return;
        }
        let value = value.clamp(0., 100.);
        let scale = (r.h / 100.).min(1.).min(r.w / 185.);
        let y = r.bottom() - 23. * scale;
        let hit = rect(r.x + 14., (y - 22.).min(r.bottom() - 44.), r.w - 28., 44.);
        if !self.register_continuous(
            id,
            hit,
            label,
            Continuous {
                min: 0.,
                max: 100.,
                value,
                key_step: 1.,
            },
        ) {
            return;
        }
        self.moonrise_focus(id, rect(hit.x, y - 16., hit.w, 32.), 8.);
        let t = self.theme;
        let accent = tokens::readable(t.accent, t.paper, tokens::TEXT_CONTRAST);
        let held = self.dragging(id);
        let press = self
            .animate(id, 1, u8::from(held) as f32, Spring::new(1024., 64.))
            .clamp(0., 1.);
        let age = self.release_age(id);
        let pulse = if held {
            0.
        } else {
            (1. - age / MotionTokens::WAVE).clamp(0., 1.)
        };
        let pull = if self.reduced { 0. } else { press };
        let text = format!("{value:.0}");
        let h = (46. + 4. * pull) * scale;
        let w = p.couture_width(&text, h).min(r.w * 0.49);
        let ink = mix(t.ink, accent, press.max(pulse.powi(3)));
        p.couture_text(
            rect(r.right() - 28. * scale - w, r.y + 50. * scale - h, w, h),
            &text,
            ink,
        );
        p.couture_text(
            rect(
                r.right() - 22. * scale,
                r.y + 2. * scale,
                22. * scale,
                17. * scale,
            ),
            "%",
            ink,
        );
        let x = hit.x + hit.w * value / 100.;
        let radius = (10. + 3. * pull + 2. * pulse.powi(4)) * scale;
        p.round(rect(hit.x, y - 1.5, hit.w, 3.), 1.5, t.rail);
        p.round(rect(hit.x, y - 1.5, x - hit.x, 3.), 1.5, t.ink);
        p.dot(x, y, radius + 4. * scale, t.paper);
        p.dot(x, y, radius, t.ink);
        if pull > 0.01 {
            p.dot(x, y, radius * 0.49 * pull, t.paper);
        }
    }
}

#[test]
fn couture_choices_and_range_hold_their_targets_and_settle() {
    let fonts = crate::Fonts::default();
    let mut surface = crate::Surface::new(400, 300).unwrap();
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    let mut frame = |ui: &mut Controls, selected, dt| {
        let mut p = Canvas {
            fonts: &fonts,
            pixels: &mut surface,
            scale: 1.,
        };
        p.pixels.fill(crate::rgb(ui.theme.paper));
        ui.begin(dt);
        ui.couture_modes(
            &mut p,
            1,
            rect(28., 72., 344., 76.),
            &["Soft", "Snap", "Bounce"],
            selected,
        );
        ui.couture_intensity(&mut p, 4, rect(28., 180., 344., 100.), "Intensity", 62.);
        ui.finish(&mut p);
    };
    frame(&mut ui, 1, 1.);
    assert_eq!(ui.hit(2).unwrap().role, Role::Choice(true));
    let before = ui.hit(1).unwrap().rect;
    ui.key(1, true);
    assert_eq!(ui.key(1, false), Some(Action::Activate(1)));
    frame(&mut ui, 0, 1. / 60.);
    assert_eq!(ui.hit(1).unwrap().rect.cx(), before.cx());
    assert_eq!(ui.pointer(1, 42., 257.), Some(Action::Set(4, 0.)));
    assert_eq!(ui.pointer(2, 358., 257.), Some(Action::Set(4, 100.)));
    assert_eq!(ui.step(4, 1), Some(Action::Set(4, 63.)));
    ui.reduced = true;
    ui.theme = Theme::new(true, 0x5638aa);
    frame(&mut ui, 2, 0.);
    assert!(!ui.moving);
    assert_eq!(ui.hit(3).unwrap().role, Role::Choice(true));
}
