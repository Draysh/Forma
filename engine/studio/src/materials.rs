//! Linked inputs let the same change play through all three responses.
use super::*;
use crate::lake::Lake;
use FontStyle::*;

pub const FINISHES: [Finish; 3] = [Finish::Fluid, Finish::Balanced, Finish::Precise];
const NAMES: [&str; 3] = ["Fluid", "Balanced", "Precise"];
pub const FIRST: Id = 100;
pub const STRIDE: Id = 10;
pub const STARS: Id = 3;
pub const FLIES: Id = 4;

const LENGTH: f32 = 3.55;
struct Sequence {
    time: f32,
    hour: usize,
    stars: f32,
    flies: bool,
}
pub struct Study {
    pub isolated: bool,
    sequence: Option<Sequence>,
    pub hour: usize,
    pub stars: f32,
    pub flies: bool,
    pub paused: bool,
    time: f32,
    comet: f32,
    phase: Motion,
    light: Motion,
    glow: Motion,
}
impl Default for Study {
    fn default() -> Self {
        Self {
            isolated: false,
            sequence: None,
            hour: 1,
            stars: 68.,
            flies: true,
            paused: false,
            time: 0.,
            comet: 2.,
            phase: Motion::at(1.),
            light: Motion::at(0.68),
            glow: Motion::at(1.),
        }
    }
}
impl Study {
    fn banner(w: f32) -> Rect {
        rect(0., 68., w, (w * 0.236).clamp(207., 354.))
    }
    pub fn height(w: f32) -> f32 {
        Self::banner(w).bottom() + if w < 860. { 812. } else { 372. }
    }
    pub fn canvas_height(&self, w: f32) -> f32 {
        if self.isolated {
            if w < 860. {
                952.
            } else {
                560.
            }
        } else {
            Self::height(w)
        }
    }
    pub fn stop(&mut self) {
        self.sequence = None;
    }
    pub fn key(&mut self, id: Id, down: bool) -> bool {
        if !(KEY..KEY + 4).contains(&id) {
            return false;
        }
        if down {
            self.stop();
            if id == KEY + 3 && self.isolated {
                self.flies = !self.flies
            } else if id == KEY + 3 {
                self.comet = 0.
            } else {
                self.hour = (id - KEY) as usize
            }
        }
        true
    }
    pub fn tick(&mut self, reduced: bool, dt: f32) -> bool {
        if reduced {
            self.stop()
        }
        if let Some(seq) = self.sequence.as_mut() {
            seq.time += dt;
            let t = seq.time;
            self.hour = (seq.hour
                + if t < 0.24 {
                    0
                } else if t < 1.6 {
                    1
                } else if t < 3.12 {
                    2
                } else {
                    0
                })
                % 3;
            self.flies = seq.flies ^ ((0.78..2.62).contains(&t));
            let ease = |start: f32, length: f32| {
                let x = ((t - start) / length).clamp(0., 1.);
                x * x * (3. - 2. * x)
            };
            let a = seq.stars;
            self.stars = (a
                + (15. - a) * ease(0.52, 0.65)
                + 77. * ease(1.40, 0.8)
                + (a - 92.) * ease(2.77, 0.64))
            .round();
            if t >= LENGTH {
                self.stop()
            }
        }
        if self.isolated {
            // Keep the hidden scene in sync without running its animation clock.
            self.phase = Motion::at(self.hour as f32);
            self.light = Motion::at(self.stars * 0.01);
            self.glow = Motion::at(if self.flies { 1. } else { 0. });
            self.comet = 2.;
            return self.sequence.is_some();
        }
        let moving = self
            .phase
            .advance(self.hour as f32, Spring::new(54., 14.6), dt, reduced)
            | self
                .light
                .advance(self.stars * 0.01, Spring::new(560., 44.), dt, reduced)
            | self.glow.advance(
                if self.flies { 1. } else { 0. },
                Spring::new(130., 20.),
                dt,
                reduced,
            );
        if reduced {
            self.comet = 2.;
            return false;
        }
        if !self.paused {
            self.time = (self.time + dt) % 3600.;
        }
        self.comet += dt;
        moving || self.comet < 1.3
    }
    pub fn apply(&mut self, a: Action) {
        let id = match a {
            Action::Activate(id) | Action::Set(id, _) => id,
        };
        if id == RUN {
            if self.sequence.is_some() {
                self.stop()
            } else {
                self.sequence = Some(Sequence {
                    time: 0.,
                    hour: self.hour,
                    stars: self.stars,
                    flies: self.flies,
                });
            }
        } else if id == DEMO {
            self.comet = 0.
        } else if id == PAUSE_SCENE {
            self.paused = !self.paused
        } else if (FIRST..FIRST + 30).contains(&id) {
            self.stop();
            match ((id - FIRST) % STRIDE, a) {
                (STARS, Action::Set(_, v)) => self.stars = v.round().clamp(0., 100.),
                (FLIES, Action::Activate(_)) => self.flies = !self.flies,
                (n @ 0..=2, Action::Activate(_)) => {
                    if n as usize == self.hour {
                        self.comet = 0.
                    }
                    self.hour = n as usize;
                }
                _ => {}
            }
        }
    }
    pub fn paint(&self, ui: &mut Controls, p: &mut Canvas, l: Layout) {
        let t = ui.theme;
        let stacked = l.width < 860.;
        let r = Self::banner(l.width);
        if self.isolated && !ui.reduced {
            let b = rect(
                l.width / 2. - 82.,
                if stacked { 83. } else { 462. },
                164.,
                46.,
            );
            let playing = self.sequence.is_some();
            let label = if playing {
                "Stop preview"
            } else {
                "Play motion"
            };
            let face = ui.keycap(p, RUN, b, label, true, ui.feel.release);
            p.center(label, face.shift(12., 0.), 16., Label, t.paper);
            if let Some(seq) = &self.sequence {
                let amount = (seq.time / LENGTH).clamp(0., 1.);
                let n = 24;
                for i in 0..n {
                    let v = i as f32 / (n - 1) as f32;
                    let d = if v < amount { 3. } else { 1.8 };
                    p.round(
                        rect(
                            face.x + 13. + (face.w - 26.) * v - d * 0.5,
                            face.bottom() + 9.,
                            d,
                            d,
                        ),
                        0.3,
                        if v < amount { t.accent } else { t.rail },
                    )
                }
            }
            p.glyph(
                if playing { Glyph::Stop } else { Glyph::Play },
                face.cx() - 47.,
                face.cy(),
                18.,
                t.paper,
            );
        }
        if !self.isolated {
            let zone = r.inset(6.);
            if !ui.reduced {
                ui.register(DEMO, zone, "Send a shooting star", Role::Button);
            }
            Lake {
                hour: self.phase.value,
                stars: self.light.value,
                flies: self.glow.value,
                time: self.time,
                comet: self.comet,
                accent: t.accent,
                paper: t.paper,
            }
            .draw(p, r);
        }
        let gap = (l.inner * 0.052).min(72.);
        let w = if stacked {
            l.inner
        } else {
            (l.inner - 2. * gap) / 3.
        };
        let top = if self.isolated {
            if stacked {
                if ui.reduced {
                    106.
                } else {
                    169.
                }
            } else {
                143.
            }
        } else {
            r.bottom() + if stacked { 33. } else { 60. }
        };
        let previous = (ui.finish, ui.feel);
        for (i, &finish) in FINISHES.iter().enumerate() {
            ui.finish_as(finish);
            let col = FIRST + i as Id * STRIDE;
            let x = l.left + if stacked { 0. } else { i as f32 * (w + gap) };
            let y = top + if stacked { i as f32 * 259. } else { 0. };
            let size = if stacked { 26. } else { 32. };
            let end = p.text(NAMES[i], x - 1., y, size, Display, t.ink);
            if i == 1 {
                p.round(rect(end + 6., y + size * 0.175, 6., 6.), 0.65, t.accent);
            }
            let bar = y + if stacked { 35. } else { 49. };
            ui.segments_with_icons(
                p,
                col,
                rect(x, bar, w, 48.),
                &["Dusk", "Night", "Dawn"],
                &[Glyph::Sunset, Glyph::Moon, Glyph::Sunrise],
                Some(self.hour),
            );
            let row = bar + if stacked { 81. } else { 94. };
            p.text("Starlight", x, row, 17., Body, t.ink);
            let val = format!("{:.0}%", self.stars);
            p.text(
                &val,
                x + w - p.width(&val, 17., Body),
                row,
                17.,
                Body,
                if ui.dragging(col + STARS) {
                    t.accent
                } else {
                    t.secondary
                },
            );
            // The lake is the one place the cat and comet belong together.
            let illustrated = !self.isolated && finish == Finish::Balanced;
            let slider = if illustrated {
                Controls::comet_slider
            } else {
                Controls::linked_slider
            };
            slider(
                ui,
                p,
                col + STARS,
                rect(x, row + 9., w, 44.),
                "Starlight",
                (0., 100.),
                self.stars,
            );
            ui.toggle_with_icon(
                p,
                col + FLIES,
                rect(x, row + if stacked { 55. } else { 66. }, w, 46.),
                "Fireflies",
                self.flies,
                illustrated.then_some(Glyph::Cat),
            );
            for hit in ui
                .hits
                .iter_mut()
                .filter(|h| (col..col + STRIDE).contains(&h.id))
            {
                hit.label = format!("{} {}", NAMES[i], hit.label);
            }
        }
        (ui.finish, ui.feel) = previous;
    }
}
