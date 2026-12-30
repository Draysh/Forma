//! A local example combining two independent time pickers and repeat days.
use super::*;
pub const FROM: Id = 81;
pub const UNTIL: Id = 84;
pub const DAYS: Id = 87;
pub const EXPORT: Id = 94;
pub const RESTORE: Id = 95;
const NAMES: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
pub struct Quiet {
    pub visible: bool,
    times: [u8; 4],
    days: u8,
}
impl Default for Quiet {
    fn default() -> Self {
        Self {
            visible: false,
            times: [22, 30, 7, 0],
            days: 31,
        }
    }
}
impl Quiet {
    pub fn duration(&self) -> u16 {
        let [a, b, c, d] = self.times.map(u16::from);
        let minutes = (1440 + c * 60 + d) - (a * 60 + b);
        if minutes > 1440 {
            minutes - 1440
        } else {
            minutes
        }
    }
    fn json(&self) -> String {
        let [a, b, c, d] = self.times;
        let days = NAMES
            .iter()
            .enumerate()
            .filter(|(i, _)| self.days & (1 << i) != 0)
            .map(|(_, name)| format!("\"{name}\""))
            .collect::<Vec<_>>()
            .join(", ");
        format!("{{\n  \"start\": \"{a:02}:{b:02}\",\n  \"end\": \"{c:02}:{d:02}\",\n  \"startDays\": [{days}],\n  \"durationMinutes\": {}\n}}",self.duration())
    }
    pub(super) fn apply(&mut self, action: Action) -> bool {
        for (start, offset) in [(FROM, 0), (UNTIL, 2)] {
            if let Some((h, m)) =
                time_change(start, (self.times[offset], self.times[offset + 1]), action)
            {
                self.times[offset] = h;
                self.times[offset + 1] = m;
                return true;
            }
        }
        match action {
            Action::Activate(id @ 87..=93) => self.days ^= 1 << (id - DAYS),
            Action::Activate(RESTORE) => {
                *self = Self {
                    visible: true,
                    ..Self::default()
                }
            }
            _ => return false,
        }
        true
    }
    pub(super) fn paint(
        &self,
        ui: &mut Controls,
        p: &mut Canvas,
        l: Layout,
        notice: Option<(Id, bool, f32)>,
    ) {
        use FontStyle::*;
        let t = ui.theme;
        let small = l.mobile;
        let w = l.inner;
        let x = l.left;
        let y = if small {
            109. + (l.height - 784.) * 0.42
        } else {
            127. + (l.height - 700.) * 0.45
        };
        let size = if small { (w * 0.115).min(42.) } else { 54. };
        let end = if ui.couture() {
            let height = size * 0.96;
            let title = "Quiet hours";
            p.couture_text(rect(x, y - height * 0.5, w, height), title, t.ink);
            x + p.couture_width(title, height)
        } else {
            let end = p.text("Quiet hours", x, y, size, Display, t.ink);
            p.round(
                rect(end + size * 0.13, y + size * 0.19, size * 0.16, size * 0.16),
                0.8,
                t.accent,
            );
            end
        };
        let minutes = self.duration();
        let duration = match (minutes / 60, minutes % 60) {
            (0, m) => format!("{m} min"),
            (h, 0) => format!("{h} hr"),
            (h, m) => format!("{h} hr {m} min"),
        };
        let duration_size = if small { 15. } else { 20. };
        let length = p.width(&duration, duration_size, Label);
        let narrow = small && end + p.width("23 hr 59 min", duration_size, Label) + 32. > x + w;
        let status_y = if narrow { y + 35. } else { y + size * 0.13 };
        p.text(
            &duration,
            if narrow { x } else { x + w - length },
            status_y,
            duration_size,
            Label,
            t.accent,
        );
        let top = status_y
            + if narrow {
                39.
            } else if small {
                49.
            } else {
                70.
            };
        let h = if narrow {
            138.
        } else if small {
            150.
        } else {
            204.
        };
        let stride = h + 48.;
        let [a, b, c, d] = self.times;
        for (i, (id, label, time)) in [(FROM, "From", (a, b)), (UNTIL, "Until", (c, d))]
            .into_iter()
            .enumerate()
        {
            let col = if small {
                rect(x, top + stride * i as f32, w, h)
            } else {
                rect(x, top, w, h).column(i, 2, 68.)
            };
            p.text(label, col.x, col.y, 17., Label, t.secondary);
            ui.time_picker(p, id, col.shift(0., 21.), label, time);
        }
        let repeat = top + if small { stride * 2. + 15. } else { h + 60. };
        let day_label = match self.days {
            0 => "Never",
            31 => "Weekdays",
            96 => "Weekends",
            127 => "Every day",
            _ => "Custom",
        };
        p.text("Repeat", x, repeat, 17., Label, t.ink);
        p.text(
            day_label,
            x + w - p.width(day_label, 16., Label),
            repeat,
            16.,
            Label,
            t.secondary,
        );
        let gap = if small { (w * 0.018).min(9.) } else { 12. };
        for (i, name) in NAMES.into_iter().enumerate() {
            let a = rect(x, repeat + 24., w, if small { 42. } else { 48. }).column(i, 7, gap);
            let short = &name[..if a.w < 46. { 2 } else { 3 }];
            ui.choice(
                p,
                DAYS + i as Id,
                a,
                short,
                self.days & (1 << i) != 0,
                ChoiceStyle::Chip,
            );
            ui.hits.last_mut().unwrap().label = name.into();
            if !ui.couture() {
                let strength = ui.animate(
                    DAYS + i as Id,
                    21,
                    ((self.days >> i) & 1) as f32,
                    Spring::new(525., 31.),
                );
                if strength > 0.01 {
                    p.dot(a.cx(), a.bottom() - 6., 2.15 * strength, t.accent);
                }
            }
        }
        let row = repeat + if small { 104. } else { 124. };
        let (label, glyph) = match notice {
            Some((EXPORT, true, _)) => ("Copied", Glyph::Done),
            Some((EXPORT, false, age)) if age > 0. => ("Retry", Glyph::Copy),
            _ => ("Copy JSON", Glyph::Copy),
        };
        let button_w = if small { (w * 0.56).max(145.) } else { 187. };
        ui.action_button(
            p,
            RESTORE,
            rect(
                if small { x } else { x + w - button_w - 143. },
                row,
                if small { w - button_w - 10. } else { 129. },
                50.,
            ),
            Item::new("Reset", super::focus::RESET_ICON),
            false,
            None,
        );
        ui.action_button(
            p,
            EXPORT,
            rect(x + w - button_w, row, button_w, 50.),
            Item::new(label, glyph),
            true,
            None,
        );
        if small {
            p.center(
                if ui.couture() {
                    "Tap either dial to shift by 12 hours"
                } else {
                    "Tap the sky to shift by 12 hours"
                },
                rect(x, row + 75., w, 0.),
                14.,
                Body,
                t.secondary,
            );
        } else {
            p.text(
                if ui.couture() {
                    "Tap a dial for ±12 hours · Scroll or type to set the time"
                } else {
                    "Scroll, drag or type a time"
                },
                x,
                row + 25.,
                16.,
                Body,
                t.secondary,
            );
        }
    }
}
impl Studio {
    pub fn show_quiet(&mut self) {
        self.change_view(false, false, false, false);
        self.quiet.visible = true;
        self.ui.cancel();
        self.ui.focus = None;
        self.ui.hover = None;
        self.picker = false;
        self.playing = false;
        self.dirty = true;
        self.scroll = Some(0.);
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale)
        }
    }
    pub(super) fn quiet_action(&mut self, action: Action) -> bool {
        match action {
            Action::Activate(id::HOME) => self.show_library(4),
            Action::Activate(EXPORT) => {
                self.copy = Some(self.quiet.json());
                self.notice = Some((EXPORT, false, 0.));
            }
            _ if self.quiet.apply(action) => self.notice = None,
            _ => return false,
        }
        true
    }
}
