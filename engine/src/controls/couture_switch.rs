//! A single round thumb and a wash which follows its leading edge.
use super::*;

impl Controls {
    /// An accessible binary switch. Draw the caption separately and provide
    /// its text as `label`. The capsule aligns to the right of the hit area.
    /// Allow at least 60 × 44 logical units for thumb travel and touch.
    pub fn couture_switch(&mut self, p: &mut Canvas, id: Id, r: Rect, label: &str, on: bool) {
        self.register(id, r, label, Role::Toggle(on));
        let t = self.theme;
        let f = self.toggle_position(id, on).clamp(0., 1.);
        let over = self.hover_amount(id);
        let held = self.stroke(id, Spring::new(1450., 70.)).clamp(0., 1.);
        let age = self.change_age(id, u8::from(on) as f32);
        let h = 36_f32.min(r.h).min((r.w - 24.).max(0.));
        if h <= 0. {
            return;
        }
        let radius = h * 0.5;
        let rail = rect(r.right() - h - 24., r.cy() - radius, h + 24., h);
        self.moonrise_focus(id, rail, radius);

        // A short exposure at commitment, followed by a much slower falloff.
        // Tying it to a change in the model also covers keyboard activation.
        let flash = if self.playful() {
            (age / 0.065).min(1.) * (1. - age / 0.38).max(0.).powi(2)
        } else {
            0.
        };
        let neutral = mix(
            t.paper,
            t.ink,
            if t.dark() { 0.22 } else { 0.46 } + 0.06 * over,
        );
        let accent = mix(t.accent, 0xfff6e8, 0.30 * flash);
        let wash = mix(neutral, accent, (2. * f).min(1.));
        // The native drag mechanism uses a 24 px span. Keep the wash and
        // thumb concentric throughout, including immediate drag reversals.
        let cx = rail.x + radius + f * 24.;
        if f < 1. {
            p.round(rail, radius, neutral);
        }
        if f > 0. {
            p.round(rect(rail.x, rail.y, h + 24. * f, h), radius, wash);
        }
        // A solid thumb adapts to pale custom accents. Keyboard focus is separate.
        let thumb = crate::tokens::readable(0xfff6e8, wash, 3.);
        let compression = if self.reduced { 0. } else { held * 1.5 };
        let size = (radius * 0.78 - compression + flash * 1.25).max(0.);
        p.dot(cx, rail.cy(), size, thumb);
    }
}

#[test]
fn couture_switch_tracks_drag_and_only_flashes_on_commit() {
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    let mut image = crate::Surface::new(110, 72).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        fonts: &crate::Fonts::default(),
        scale: 1.,
    };
    let mut draw = |ui: &mut Controls, on, dt| {
        ui.begin(dt);
        p.pixels.fill(crate::rgb(ui.theme.paper));
        ui.couture_switch(&mut p, 7, rect(10., 8., 86., 56.), "Mirror", on);
        ui.finish(&mut p);
        p.pixels.data().to_vec()
    };
    let idle = draw(&mut ui, false, 1.);
    assert_eq!(ui.hit(7).unwrap().role, Role::Toggle(false));
    ui.pointer(1, 54., 36.);
    ui.pointer(0, 66., 36.);
    draw(&mut ui, false, 0.03);
    assert_eq!(ui.motion[&(7, 1)].value, 0.5);
    ui.pointer(0, 54., 36.);
    draw(&mut ui, false, 0.01);
    assert_eq!(ui.motion[&(7, 1)].value, 0.);
    assert_eq!(ui.pointer(2, 78., 98.), None);
    assert!(!ui.waves.contains_key(&7));
    assert!(draw(&mut ui, false, 1.) == idle);
    ui.key(7, true);
    assert_eq!(ui.key(7, false), Some(Action::Activate(7)));
    let in_flight = draw(&mut ui, true, 0.07);
    assert!(ui.waves.contains_key(&7));
    let settled = draw(&mut ui, true, 1.);
    assert!(in_flight != settled && settled != idle);
    assert!(!ui.moving);
    ui.reduced = true;
    for light in [false, true] {
        ui.theme = Theme::new(light, 0xb69aff);
        let off = draw(&mut ui, false, 0.);
        let on = draw(&mut ui, true, 0.);
        assert!(on != off && on == draw(&mut ui, true, 1.));
        assert!(!ui.moving);
    }
}
