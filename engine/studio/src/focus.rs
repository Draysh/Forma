//! An example of composing controls with a clock and a piece of living art.
use super::*;
pub const DIAL: Id = 71;
pub const LANDSCAPE: Id = 72;
pub const MINUTES: Id = 75;
pub const START: Id = 76;
pub const RESET_TIMER: Id = 77;
pub(super) const RESET_ICON: Glyph = Glyph::Reset;
pub struct Focus {
    pub visible: bool,
    pub timer: Countdown,
    scene: usize,
    now: f64,
    shot: Option<f64>,
    elapsed: f32,
    still_star: bool,
}
impl Default for Focus {
    fn default() -> Self {
        Self {
            visible: false,
            timer: Countdown::new(1500),
            scene: 0,
            now: 0.,
            shot: None,
            elapsed: 0.,
            still_star: false,
        }
    }
}
impl Focus {
    pub fn sync(&mut self, now: f64) {
        if !now.is_finite() || now < self.now {
            return;
        }
        if let Some(start) = self.shot {
            self.elapsed += ((now.min(start + 1.4) - self.now).max(0.)) as f32;
            if now >= start + 1.4 {
                self.shot = None
            }
        }
        self.now = now;
        if self.timer.sync(now) && self.visible {
            self.shot = Some(now)
        }
    }
    pub(super) fn apply(&mut self, action: Action) -> bool {
        match action {
            Action::Activate(START) if self.timer.running() => self.timer.pause(),
            Action::Activate(START) => {
                self.timer.start();
                self.shot = Some(self.now)
            }
            Action::Activate(DIAL) => {
                self.shot = Some(self.now);
                self.still_star = !self.still_star
            }
            Action::Activate(RESET_TIMER) => {
                self.timer.reset(self.timer.duration());
                self.shot = None
            }
            Action::Activate(id @ 72..=74) => self.scene = (id - LANDSCAPE) as usize,
            Action::Set(MINUTES, v) => {
                let duration = v.round().clamp(1., 60.) as u32 * 60;
                if duration != self.timer.duration() {
                    self.timer.reset(duration);
                    self.shot = None
                }
            }
            _ => return false,
        }
        true
    }
    pub(super) fn paint(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout) {
        use FontStyle::*;
        let t = ui.theme;
        let small = l.mobile;
        let d = if small {
            l.inner.min(l.height - 408.)
        } else {
            l.inner * 0.466
        };
        let spare = if small {
            (l.height - d - 412.).max(0.)
        } else {
            l.height - 690.
        };
        let top = if small {
            81. + spare * 0.43
        } else {
            363. + spare * 0.5 - d * 0.5
        };
        let dial = rect(
            l.left + if small { (l.inner - d) * 0.5 } else { 0. },
            top,
            d,
            d,
        );
        let x = if small {
            l.left
        } else {
            l.left + l.inner * 0.57
        };
        let w = if small { l.inner } else { l.inner * 0.39 };
        let y = if small {
            dial.bottom() + 43. + (spare * 0.10).min(42.)
        } else {
            206. + spare * 0.5
        };
        if ui.couture() {
            let cap = if small { 30. } else { (w * 0.12).min(44.) };
            p.couture_text(rect(x, y - cap * 0.5, w, cap), "Focus timer", t.ink);
        } else {
            let size = if small { 30. } else { (w * 0.14).min(55.) };
            let right = p.text("Focus timer", x, y, size, Display, t.ink);
            p.round(
                rect(
                    right + size * 0.13,
                    y + size * 0.19,
                    size * 0.16,
                    size * 0.16,
                ),
                size * 0.08,
                t.accent,
            );
        }
        let (status, action, icon) = if self.timer.running() {
            ("Focusing", "Pause", Glyph::Pause)
        } else if self.timer.seconds_left() == 0 {
            ("Complete", "Again", Glyph::Play)
        } else if self.timer.progress() > 0. {
            ("Paused", "Resume", Glyph::Play)
        } else {
            ("Ready", "Start", Glyph::Play)
        };
        self.dial(ui, p, dial, status);
        let top = y + if small { 35. } else { 68. };
        ui.segments_with_icons(
            p,
            LANDSCAPE,
            rect(x, top, w, 54.),
            &["Lake", "City", "Dunes"],
            &[Glyph::Hills, Glyph::City, Glyph::Sunset],
            Some(self.scene),
        );
        let label = top + if small { 91. } else { 111. };
        let minutes = self.timer.duration() / 60;
        let value = format!("{minutes} min");
        p.text("Duration", x, label, 18., Label, t.ink);
        p.text(
            &value,
            x + w - p.width(&value, 18., Label),
            label,
            18.,
            Label,
            t.secondary,
        );
        ui.precise_slider(
            p,
            MINUTES,
            rect(x, label + 11., w, 44.),
            "Duration in minutes",
            (1., 60.),
            minutes as f32,
        );
        let row = label + if small { 74. } else { 94. };
        let a = rect(x, row, (w - 14.) * 0.57, 54.);
        ui.action_button(p, START, a, Item::new(action, icon), true, None);
        ui.action_button(
            p,
            RESET_TIMER,
            rect(a.right() + 14., row, w - a.w - 14., 54.),
            Item::new("Reset", RESET_ICON),
            false,
            None,
        );
    }
    fn dial(&mut self, ui: &mut Controls, p: &mut Canvas, dial: Rect, status: &str) {
        use FontStyle::*;
        let t = ui.theme;
        let (x, y, r) = (dial.cx(), dial.cy(), dial.w * 0.5);
        let face = dial.inset(r * 0.141);
        let left = self.timer.seconds_left();
        let time = format!("{:02}:{:02}", left / 60, left % 60);
        ui.register(
            DIAL,
            face,
            &format!("{status}, {time} remaining. Send a shooting star"),
            Role::Button,
        );
        if ui.couture() {
            ui.moonrise_focus(DIAL, face, face.w * 0.5);
        }
        let hover = ui.hover_amount(DIAL);
        let weights = std::array::from_fn(|i| {
            ui.animate(
                DIAL,
                10 + i as u8,
                (self.scene == i) as u8 as f32,
                Spring::new(135., 22.),
            )
            .clamp(0., 1.)
        });
        if ui.reduced {
            self.shot = None
        }
        let comet = if ui.reduced && self.still_star {
            0.35
        } else {
            self.shot
                .map_or(2., |start| ((self.now - start) / 1.2) as f32)
        };
        ui.moving |= self.shot.is_some();
        let paper = mix(0x101018, 0x252437, hover * 0.25);
        p.dot(x, y, face.w * 0.5, paper);
        lake::landscape(
            p,
            face,
            weights,
            lake::Lake {
                hour: 1.,
                stars: 0.74,
                flies: 0.66,
                time: self.elapsed,
                comet,
                accent: t.accent,
                paper,
            },
        );
        let iris = mix(t.accent, 0xffffff, if t.dark() { 0.27 } else { 0.65 });
        // Hold between second boundaries so the marker never requests a continuous redraw.
        let progress = 1. - left as f32 / self.timer.duration().max(1) as f32;
        let progress = ui
            .animate(DIAL, 5, progress, Spring::new(250., 31.))
            .clamp(0., 1.);
        let pulse = if comet < 1. && !ui.reduced {
            (comet * std::f32::consts::PI).sin()
        } else {
            0.
        };
        let (dx, dy) = (progress * std::f32::consts::TAU).sin_cos();
        if ui.couture() {
            use forma_engine::tokens::{readable, CONTROL_CONTRAST};
            let accent = readable(t.accent, t.paper, CONTROL_CONTRAST);
            let orbit = dial.inset(r * 0.061);
            let track = mix(t.paper, t.ink, 0.28 + hover * 0.14);
            p.arc(orbit, -0.25, 1., 1.5, track);
            // Echo the shooting star across the rim. Only the solid arc and its
            // marker track elapsed time, even while the reflection passes.
            if pulse > 0. {
                let glow = mix(track, t.ink, pulse);
                p.arc(orbit, -0.44 + 0.32 * comet, 0.065 * pulse, 2., glow);
            }
            p.arc(orbit, -0.25, progress, 3., accent);
            p.dot(
                x + dx * orbit.w * 0.5,
                y - dy * orbit.h * 0.5,
                (r * 0.024).max(4.),
                accent,
            );
        } else {
            for i in 0..120 {
                let f = i as f32 / 120.;
                let (dx, dy) = (std::f32::consts::TAU * f).sin_cos();
                let major = i % 5 == 0;
                let distance = (f - progress).abs();
                let near = (1. - distance.min(1. - distance) * 48.).max(0.);
                let wave = (1. - (f.min(1. - f) - comet * 0.68).abs() * 10.).max(0.) * pulse;
                let ink = mix(t.paper, t.ink, if major { 0.72 } else { 0.32 });
                let color = mix(
                    ink,
                    t.accent,
                    if f < progress { 1. } else { near.max(wave) },
                );
                let outer = r * (0.985 + wave * 0.026);
                let inner = r * (if major { 0.904 } else { 0.94 } - 0.02 * near);
                p.line(
                    &[
                        (x + dx * inner, y - dy * inner),
                        (x + dx * outer, y - dy * outer),
                    ],
                    (r * 0.008).max(1.3) + near,
                    color,
                )
            }
            p.dot(x + dx * r * 0.946, y - dy * r * 0.946, r * 0.023, t.accent);
        }
        let size = r * 0.405;
        for (i, c) in time.chars().enumerate() {
            let cx = x + size * [-1.12, -0.48, 0., 0.48, 1.12][i];
            p.center(
                &c.to_string(),
                rect(cx, y - r * 0.235, 0., 0.),
                size,
                Display,
                if ui.couture() { 0xfffaf2 } else { 0xfaf9ff },
            );
        }
        p.center(
            status,
            rect(x, y - r * 0.57, 0., 0.),
            (r * 0.081).max(14.),
            Label,
            if ui.couture() {
                mix(t.accent, 0xfffaf2, 0.74)
            } else {
                iris
            },
        );
    }
}

#[test]
fn couture_timer_remains_readable_without_motion() {
    let mut scene = Studio::default();
    scene.ui.set_couture(true);
    scene.show_focus();
    scene.set_os_reduce(true);
    for width in [320., 390., 1280.] {
        scene.resize_viewport(width, 800., 1.);
        scene.render(0.);
        let face = scene.ui.hit(DIAL).unwrap().rect;
        let landscape = scene.ui.hit(LANDSCAPE).unwrap().rect;
        assert!(face.right() <= landscape.x || face.bottom() <= landscape.y);
        assert!(scene
            .ui
            .hit(DIAL)
            .unwrap()
            .label
            .starts_with("Ready, 25:00"));
    }
    scene.apply(Action::Activate(START));
    scene.render(0.);
    assert!(scene.focus.shot.is_none());
    assert!(scene.ui.hit(DIAL).unwrap().label.starts_with("Focusing"));
    scene.apply(Action::Activate(RESET_TIMER));
    scene.render(0.);
    assert!(scene
        .ui
        .hit(DIAL)
        .unwrap()
        .label
        .starts_with("Ready, 25:00"));
}
