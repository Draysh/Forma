//! A save action with an ivory face and a single passing band of colour.
use super::*;

impl Controls {
    /// Register a button and draw a confirmation when the host changes
    /// `saved` from false to true. Set it back to false after an edit.
    /// Keep a stable ID for the lifetime of the action. The study uses 344 × 92.
    pub fn couture_save(
        &mut self,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        label: &str,
        done_label: &str,
        saved: bool,
    ) {
        self.register(id, r, if saved { done_label } else { label }, Role::Button);
        self.moonrise_focus(id, r, 0.);
        let t = self.theme;
        let animate = self.playful();
        let press = self.stroke(id, Spring::new(1024., 64.)).clamp(0., 1.);
        let press = if self.reduced { 0. } else { press };
        // Start in the host's actual state, including on a recycled row.
        // The confirmation uses elapsed seconds so the sweep always lasts
        // 600 ms, independently of the shorter key release animation.
        let goal = u8::from(saved) as f32;
        let fresh = !self.selections.contains_key(&id);
        let (mark, seen) = self
            .selections
            .entry(id)
            .or_insert((Motion::at(goal), true));
        *seen = true;
        let k = if animate {
            let v = goal + (mark.value - goal) * (-12. * self.dt).exp();
            if (v - goal).abs() < 0.001 {
                goal
            } else {
                v
            }
        } else {
            goal
        };
        *mark = Motion::at(k);
        let elapsed = self.motion.entry((id, 48)).or_insert(Motion::at(goal));
        elapsed.value = if !animate || fresh || !saved {
            goal
        } else {
            (elapsed.value + self.dt / 0.6).min(1.)
        };
        self.moving |= k != goal || elapsed.value != goal;
        if r.w <= 0. || r.h <= 0. {
            return;
        }
        let scale = (r.h / 92.).min(r.w / 175.);
        let inset = press * 3. * scale;
        let area = r.inset(inset);
        p.round(area, 0., t.ink);
        if saved && elapsed.value < 1. {
            let sweep = elapsed.value.powf(0.65);
            let start = (sweep * 1.9 - 0.9).max(0.);
            let end = (sweep * 1.9).min(1.);
            if end > start {
                // Both the ivory and the colour pass beneath the same text.
                // Keep its contrast if the host chooses a very dark accent.
                let mut fill = t.accent;
                for i in 1..=16 {
                    if crate::contrast(fill, t.paper) >= crate::tokens::TEXT_CONTRAST {
                        break;
                    }
                    fill = mix(t.accent, t.ink, i as f32 / 16.);
                }
                p.round(
                    rect(
                        area.x + area.w * start,
                        area.y,
                        area.w * (end - start),
                        area.h,
                    ),
                    0.,
                    fill,
                );
            }
        }
        let complete = k > 0.5;
        let h = if complete { 33. } else { 42. } * scale * (1. - 0.045 * press);
        p.couture_text(
            rect(
                area.x + 21. * scale,
                area.cy() - h * 0.5 + if complete { 0. } else { 4. * scale },
                area.w - 111. * scale,
                h,
            ),
            if complete { done_label } else { label },
            t.paper,
        );
        // Rotate the shaft into the short arm of the check. Collapse the
        // lower arrowhead into the elbow while keeping the stroke even.
        let x = r.right() - (44. - 4. * press) * scale;
        let point = |u: f32, v: f32| (x + u * scale, area.cy() + v * scale);
        let a = point(-14. + 1.5 * k, 0.);
        let b = point(14. - 18. * k, 9. * k);
        let c = point(4. + 9. * k, -10. + k);
        let d = point(4. + 4. * k, 10. - 10. * k);
        p.line(&[a, b, c], 3.2 * scale, t.paper);
        if k < 0.98 {
            p.line(
                &[
                    b,
                    (b.0 + (d.0 - b.0) * (1. - k), b.1 + (d.1 - b.1) * (1. - k)),
                ],
                3.2 * scale,
                t.paper,
            );
        }
    }
}

#[test]
fn confirmation_waits_for_host_and_returns_to_rest() {
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    let fonts = crate::Fonts::default();
    let mut pixels = crate::Surface::new(360, 108).unwrap();
    let r = rect(8., 8., 344., 92.);
    let mut draw = |ui: &mut Controls, saved, dt| {
        let mut p = Canvas {
            pixels: &mut pixels,
            fonts: &fonts,
            scale: 1.,
        };
        p.pixels.fill(crate::rgb(ui.theme.paper));
        ui.begin(dt);
        ui.couture_save(&mut p, 11, r, "Save preset", "Saved", saved);
        ui.finish(&mut p);
        assert_eq!(ui.hit(11).unwrap().rect, r);
        p.pixels.data().to_vec()
    };
    let ready = draw(&mut ui, false, 1.);
    ui.pointer(1, r.cx(), r.cy());
    draw(&mut ui, false, 0.12);
    assert_eq!(ui.pointer(2, 0., 0.), None);
    assert!(ready == draw(&mut ui, false, 1.));
    ui.focus = Some(11);
    ui.key(11, true);
    draw(&mut ui, false, 0.12);
    assert_eq!(ui.key(11, false), Some(Action::Activate(11)));
    ui.focus = None;
    assert!(ready == draw(&mut ui, false, 1.));
    let live = draw(&mut ui, true, 0.2);
    assert!(ui.moving);
    assert_eq!(ui.hit(11).unwrap().label, "Saved");
    let done = draw(&mut ui, true, 0.5);
    assert!(!ui.moving);
    assert!(live != done && ready != done);
    assert!(done == draw(&mut ui, true, 0.03));
    ui.reduced = true;
    assert!(ready == draw(&mut ui, false, 0.));
    assert!(done == draw(&mut ui, true, 0.));
    assert!(!ui.moving);
}
