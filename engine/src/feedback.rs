//! One-shot feedback for a host-owned operation. Timing starts at the event,
//! never at a guessed completion percentage.
use crate::{mix, rect, Canvas, Controls, Glyph, Id, Rect, Spring};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feedback {
    #[default]
    Notice,
    Undo,
    Success,
    Warning,
    Question,
}

impl Controls {
    /// Paint inside a 32 px square. Pass seconds since the event and stop
    /// requesting frames when the controls settle. Supply a separate text label.
    pub fn feedback_mark(&mut self, p: &mut Canvas, r: Rect, cue: Feedback, age: f32) {
        let t = self.theme;
        let x = r.cx();
        let y = r.cy();
        let ink = match cue {
            Feedback::Success => t.status.success,
            Feedback::Warning => t.status.warning,
            _ => t.accent,
        };
        let u = if self.playful() {
            (age / 0.30).clamp(0., 1.)
        } else {
            1.
        };
        self.moving |= u < 1.;
        let settle = (1. - u).powi(2);
        let size = r.w.min(r.h) * 0.60;
        let glyph = match cue {
            Feedback::Success => Glyph::Done,
            Feedback::Undo => Glyph::Undo,
            Feedback::Question => Glyph::Question,
            Feedback::Warning => Glyph::Warning,
            Feedback::Notice => Glyph::Notice,
        };
        // A single short approach into the final pose. Keep status marks centered.
        let (dx, dy) = match cue {
            Feedback::Undo => (size * 0.18 * settle, 0.),
            Feedback::Success | Feedback::Warning => (0., 0.),
            _ => (0., size * 0.13 * settle),
        };
        if self.moonrise() && cue == Feedback::Success && u < 1. {
            // Write the check in two strokes, resolving to the same vector
            // icon when reduced motion skips directly to the final pose.
            let draw = 1. - settle;
            let a = (draw / 0.36).min(1.);
            let b = ((draw - 0.36) / 0.64).max(0.);
            let unit = size / 18.;
            let stroke = [
                (x - 6.6 * unit, y + 0.5 * unit),
                (x + (-6.6 + a * 4.45) * unit, y + (0.5 + a * 4.2) * unit),
                (x + (-2.15 + b * 8.75) * unit, y + (4.7 - b * 9.4) * unit),
            ];
            if a > 0. {
                p.line(&stroke[..if b > 0. { 3 } else { 2 }], 2.25 * unit, ink);
            }
        } else {
            p.glyph(glyph, x + dx, y + dy, size * (1. - 0.24 * settle), ink);
        }
    }

    /// Explicit opt-in for the original export companion. The 36 × 22 slot sits
    /// above the result, outside its text, hit area and focus ring.
    pub fn export_visit(&mut self, p: &mut Canvas, r: Rect, age: f32) {
        if !self.playful() || !(0.0..1.55).contains(&age) {
            return;
        }
        self.moving = true;
        let unit = (p.scale * (r.w / 16.).min(r.h / 10.)).floor() as i32;
        if age < 0.21 || unit < 1 {
            return;
        }
        // Peek, blink, bat the glint away and duck back down.
        let enter = ((age - 0.21) / 0.3).clamp(0., 1.);
        let exit = ((age - 1.19) / 0.33).clamp(0., 1.);
        let rows = (8. * (1. - (1. - enter).powi(3)) * (1. - exit.powi(2))).round() as i32;
        let left = (r.cx() * p.scale - 4.5 * unit as f32).round() as i32;
        let base = (r.bottom() * p.scale).floor() as i32;
        let mut face = Glyph::Cat.rows();
        if (0.66..0.77).contains(&age) {
            face[4] = 0x1ff;
            face[5] = 0x139;
        } else if (0.86..1.19).contains(&age) {
            face[4] = 0x1dd;
            face[5] = 0x1dd;
        }
        let ink = mix(self.theme.accent, self.theme.ink, 0.64);
        for y in 0..rows {
            for x in 0..9 {
                if face[y as usize] & (1 << (8 - x)) != 0 {
                    p.cells(left + x * unit, base - (rows - y) * unit, unit, unit, ink);
                }
            }
        }
        let reach = ((age - 0.94) / 0.18).clamp(0., 1.);
        let paw = (3. * (std::f32::consts::PI * reach).sin()).round() as i32;
        for (x, delay) in [(-1, 0.39), (8, 0.46)] {
            if age > delay && age < delay + 0.91 {
                let raised = if x == 8 { paw } else { 0 };
                p.cells(
                    left + (x + i32::from(raised > 0)) * unit,
                    base - (1 + raised) * unit,
                    2 * unit,
                    unit,
                    self.theme.accent,
                );
            }
        }
        let t = (age - 0.79) / 0.52;
        if (0.0..1.).contains(&t) {
            let d = unit as f32 / p.scale;
            let drop = (t / 0.46).min(1.);
            let bounce = ((t - 0.46) / 0.54).max(0.);
            p.spark(
                r.cx() + (6. - 0.5 * drop + 1.25 * bounce) * d,
                r.bottom() - (8. - 3.5 * drop * drop + 3. * bounce * (2. - bounce)) * d,
                d * 1.15 * (std::f32::consts::PI * t).sin(),
                self.theme.accent,
            );
        }
    }

    /// The highlighted tip trails the reported fraction. It cannot run past
    /// actual progress and snaps back immediately if a new job starts.
    pub fn task_progress(&mut self, p: &mut Canvas, id: Id, r: Rect, fraction: f32) {
        let t = self.theme;
        let v = if fraction.is_finite() {
            fraction.clamp(0., 1.)
        } else {
            0.
        };
        if r.w <= 0. || r.h <= 0. {
            return;
        }
        let edge = r.w * v;
        let tail = self
            .animate(id, 6, edge, Spring::new(220., 29.))
            .clamp(0., edge);
        if self.moonrise() {
            let ink = crate::tokens::readable(t.accent, t.paper, crate::tokens::CONTROL_CONTRAST);
            p.round(r, r.h * 0.5, t.well);
            p.round(rect(r.x, r.y, edge, r.h), r.h * 0.5, ink);
            // The stroke contracts into the measured edge on release.
            let span = (edge - tail).min(r.h * 5.);
            if self.playful() && span > 0.01 {
                let pressure = (span / r.h).min(1.);
                let nib = rect(r.x + edge - span, r.y, span, r.h);
                p.round(nib, r.h * 0.5, mix(ink, t.ink, 0.24 * pressure));
            }
            return;
        }
        p.progress(r, v, t);
        let w = (edge - tail).min(r.h * 3.);
        if w >= r.h && !self.reduced {
            p.round(
                rect(r.x + edge - w, r.y, w, r.h),
                r.h / 2.,
                mix(t.accent, t.ink, 0.28),
            );
        }
    }
}

/// The host owns the job. A finished transfer need not mean the result is ready.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LoadState {
    Idle,
    Running { elapsed: f32, fraction: Option<f32> },
    Cancelled,
    Ready,
}

impl Controls {
    /// A named preset and one stable action target in a 104 px tall row.
    /// Activate starts, cancels or replays according to the host's current state.
    /// Pass elapsed seconds while running. Leave fraction unset for unknown duration.
    pub fn preset_loader(&mut self, p: &mut Canvas, id: Id, r: Rect, name: &str, state: LoadState) {
        use crate::{FontStyle::Body, Item};
        use LoadState::*;
        let t = self.theme;
        let accent = crate::tokens::readable(t.accent, t.paper, crate::tokens::CONTROL_CONTRAST);
        let done = self
            .animate(
                id,
                43,
                u8::from(state == Ready) as f32,
                Spring::new(700., 48.),
            )
            .clamp(0., 1.);
        let mark = rect(r.x, r.y + 1., 44., 44.);
        let (status, action) = match state {
            Idle | Cancelled => {
                p.moonrise_glyph(
                    Glyph::Moon,
                    mark.cx(),
                    mark.cy(),
                    29.,
                    if state == Idle { accent } else { t.secondary },
                );
                (
                    if state == Idle {
                        "Preset"
                    } else {
                        "Loading cancelled"
                    }
                    .to_owned(),
                    Item::new("Load preset", Glyph::Download),
                )
            }
            Running { elapsed, fraction } => {
                let phase = if self.reduced || !elapsed.is_finite() {
                    0.
                } else {
                    elapsed
                };
                p.moonrise_spinner(mark.inset(3.), phase, t);
                let label = match fraction.filter(|f| f.is_finite()) {
                    Some(v) => format!("Loading · {}%", (100. * v.clamp(0., 1.)) as u32),
                    None => "Loading".to_owned(),
                };
                (label, Item::new("Cancel", Glyph::Close))
            }
            Ready => {
                let radius = 17. + 3. * (1. - done);
                let seal = mix(t.ink, accent, done);
                p.dot(mark.cx(), mark.cy(), radius, seal);
                p.moonrise_glyph(
                    Glyph::Done,
                    mark.cx(),
                    mark.cy(),
                    19.,
                    if crate::contrast(t.paper, seal) > crate::contrast(t.ink, seal) {
                        t.paper
                    } else {
                        t.ink
                    },
                );
                (
                    "Preset loaded".to_owned(),
                    Item::new("Replay", Glyph::Reset),
                )
            }
        };
        let x = r.x + 56.;
        let space = (r.w - 56.).max(0.);
        let name_box = rect(x, r.y, space, 21.);
        let reveal = if state == Ready { done } else { 1. };
        p.couture_reveal(name_box, name, t.ink, accent, reveal);
        let caption = crate::inspector::fit(p, &status, space, 15., Body);
        p.text(&caption, x, r.y + 38., 15., Body, t.secondary);
        self.action_button(p, id, rect(r.x, r.y + 60., r.w, 44.), action, false, None);
        self.describe(id, format!("{name}. {status}"));
    }
}

#[test]
fn moonrise_task_stroke_never_advances_past_the_reported_fraction() {
    let fonts = crate::Fonts::default();
    let mut pixels = crate::Surface::new(220, 32).unwrap();
    let mut p = Canvas {
        pixels: &mut pixels,
        scale: 2.,
        fonts: &fonts,
    };
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    let r = rect(5., 4., 100., 8.);
    ui.begin(0.);
    ui.task_progress(&mut p, 1, r, 0.);
    let empty = p.pixels.clone();
    for v in [0.5_f32, 0.75, 0.25, 0., f32::NAN] {
        ui.begin(1. / 60.);
        p.pixels.fill(tiny_skia::Color::TRANSPARENT);
        ui.task_progress(&mut p, 1, r, v);
        let edge = 10 + (v * 200.) as usize;
        for y in 0..32 {
            for x in edge..220 {
                assert_eq!(p.pixels.pixel(x as u32, y), empty.pixel(x as u32, y));
            }
        }
    }
    ui.reduced = true;
    ui.begin(1. / 60.);
    ui.task_progress(&mut p, 1, r, 0.75);
    assert!(!ui.moving);
}

#[test]
fn preset_loader_never_invents_a_percentage_or_finishes_before_the_host() {
    let fonts = crate::Fonts::default();
    let mut surface = crate::Surface::new(240, 104).unwrap();
    let mut p = Canvas {
        pixels: &mut surface,
        scale: 1.,
        fonts: &fonts,
    };
    let mut ui = Controls::default();
    ui.set_couture(true);
    ui.reduced = true;
    for (state, action, description) in [
        (LoadState::Idle, "Load preset", "Night. Preset"),
        (
            LoadState::Running {
                elapsed: 18.,
                fraction: None,
            },
            "Cancel",
            "Night. Loading",
        ),
        (
            LoadState::Cancelled,
            "Load preset",
            "Night. Loading cancelled",
        ),
        (
            LoadState::Running {
                elapsed: 3.,
                fraction: Some(1.),
            },
            "Cancel",
            "Night. Loading · 100%",
        ),
        (LoadState::Ready, "Replay", "Night. Preset loaded"),
    ] {
        ui.begin(0.016);
        ui.preset_loader(&mut p, 1, rect(0., 0., 240., 104.), "Night", state);
        assert_eq!(ui.hit(1).unwrap().label, action);
        assert_eq!(ui.description(1), Some(description));
        assert_eq!(ui.hit(1).unwrap().rect.y, 60.);
    }
}
