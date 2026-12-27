//! Accented preview stamps on one integer pixel grid. Only whole cells move.
use super::*;
struct Stamp<'a, 'b> {
    p: &'a mut Canvas<'b>,
    x: f32,
    y: f32,
    u: f32,
    age: f32,
    t: Theme,
}
impl Stamp<'_, '_> {
    fn dot(&mut self, i: i32, j: i32, c: Ink) {
        let lag = (i + 30) as f32 * 0.0016;
        let q = ((self.age - lag) / 0.28).clamp(0., 1.);
        if q <= 0. {
            return;
        }
        let fall = ((1. - q).powi(3) * 6.).round();
        self.p.pixel(
            self.x + i as f32 * self.u,
            self.y + (j as f32 + fall) * self.u,
            self.u,
            c,
        );
    }
    fn bar(&mut self, x: i32, y: i32, w: i32, c: Ink) {
        for i in x..x + w {
            self.dot(i, y, c)
        }
    }
    fn star(&mut self, x: i32, y: i32, size: i32, c: Ink) {
        self.bar(x - size, y, size * 2 + 1, c);
        for j in -size..=size {
            self.dot(x, y + j, c)
        }
        if size >= 3 {
            for j in [-1, 1] {
                self.bar(x - 1, y + j, 3, c)
            }
        }
    }
    fn stars(&mut self) {
        for (i, (x, y, r)) in [
            (-23, -12, 1),
            (-16, -19, 0),
            (-24, 7, 0),
            (21, -16, 1),
            (24, -6, 0),
            (22, 9, 1),
            (-22, 16, 0),
            (13, 19, 0),
            (10, -20, 0),
        ]
        .into_iter()
        .enumerate()
        {
            let q = (self.age - i as f32 * 0.029) * 8.;
            let blink = if (0.0..std::f32::consts::PI).contains(&q) {
                q.sin()
            } else {
                0.
            };
            self.star(
                x,
                y,
                r + (blink * 1.6).round() as i32,
                mix(self.t.accent, self.t.ink, blink),
            );
        }
    }
    fn cat(&mut self, x: i32, y: i32, asleep: bool) {
        let ink = if self.t.dark() { 0xf4f3ff } else { 0x282639 };
        let accent = self.t.accent;
        let shade = mix(ink, accent, 0.65);
        let eye = if self.t.dark() { 0x211c38 } else { 0xf6f2fe };
        let blink = asleep || (0.24..0.34).contains(&self.age);
        let y = y - if asleep {
            0
        } else {
            (4. * (1. - self.age / 0.4).max(0.).powi(2)).round() as i32
        };
        for i in 0..12 {
            let height = (i as f32 * 0.49 + self.age.min(0.62) * 5.).sin() * i as f32 * 0.27;
            for k in 0..2 {
                self.bar(x + 4 + i, y - 1 + k + height.round() as i32, 2, shade)
            }
        }
        for (j, row) in [
            ".#.........#.",
            ".##.......##.",
            ".###.....###.",
            ".###########.",
            "#############",
            "#############",
            "#############",
            "#############",
            "#############",
            ".###########.",
            "..+++++++++..",
            "...#######...",
            "..#########..",
            "..#########..",
            ".####...####.",
        ]
        .iter()
        .enumerate()
        {
            for (i, b) in row.bytes().enumerate() {
                if b == b'.' {
                    continue;
                }
                let c = if b == b'+' {
                    accent
                } else if i > 9 || j == 14 {
                    shade
                } else {
                    ink
                };
                self.dot(x + i as i32 - 6, y + j as i32 - 14, c);
            }
        }
        for sign in [-1, 1] {
            self.dot(x + 3 * sign, y - 8, eye);
            if blink {
                self.dot(x + 4 * sign, y - 8, eye)
            } else {
                self.dot(x + 3 * sign, y - 9, eye)
            }
        }
        self.dot(x, y - 7, eye);
        self.bar(x + 2, y - 3, 3, accent);
        self.bar(x + 3, y - 2, 2, accent);
    }
    fn moon(&mut self) {
        let t = self.t;
        for j in -17..=17 {
            for i in -17..=17 {
                let d = i * i + j * j;
                let hollow = (i - 8) * (i - 8) + (j + 8) * (j + 8);
                if d > 300 || hollow < 262 {
                    continue;
                }
                let c = if d > 251 {
                    mix(t.accent, t.well, 0.43)
                } else if hollow < 309 {
                    mix(t.accent, t.ink, 0.52)
                } else {
                    t.accent
                };
                self.dot(i, j + 1, c);
            }
        }
        for (x, y) in [(-11, 6), (-6, 13), (-8, 10), (-13, -3)] {
            for j in 0..2 {
                self.bar(x, y + j, 2, mix(t.accent, t.well, 0.3))
            }
        }
        self.cat(0, 6, false);
        self.star(7, -12, 2, t.ink);
    }
    fn cloud(&mut self) {
        let t = self.t;
        for j in 3..=11 {
            for i in -20..=20 {
                let cloud = [(-15, 10, 4), (-9, 9, 6), (0, 8, 8), (9, 9, 5), (15, 11, 4)];
                if cloud
                    .iter()
                    .any(|(x, y, r)| (i - x) * (i - x) + (j - y) * (j - y) <= r * r + r)
                {
                    self.dot(i, j, t.accent);
                }
            }
        }
        for (j, w) in [18, 17, 15, 12].into_iter().enumerate() {
            self.bar(
                -w,
                12 + j as i32,
                w * 2 + 1,
                if j == 0 {
                    t.accent
                } else {
                    mix(t.accent, t.well, 0.36)
                },
            );
        }
        self.cat(-3, 4, true);
        for (x, y) in [(6, -10), (12, -16)] {
            self.bar(x, y, 4, t.ink);
            self.dot(x + 2, y + 1, t.ink);
            self.dot(x + 1, y + 2, t.ink);
            self.bar(x, y + 3, 4, t.ink);
        }
    }
    fn sunrise(&mut self) {
        let t = self.t;
        let q = (self.age / 0.4).min(1.);
        let offset = ((1. - q).powi(3) * 10.).round() as i32;
        for j in -11..=0 {
            for i in -11..=11 {
                if i * i + j * j <= 132 && j + offset <= 0 {
                    self.dot(i, j + offset + 3, t.accent)
                }
            }
        }
        for sign in [-1, 1] {
            for i in 0..4 {
                self.dot(sign * (12 + i), -9 - i, t.accent);
                self.dot(sign * (17 + i), -2, t.accent);
            }
        }
        self.bar(-21, 5, 43, t.ink);
        for (j, w) in [10, 7, 5, 2].into_iter().enumerate() {
            let y = 8 + 3 * j as i32;
            let shift = if j % 2 == 0 { 1 } else { -1 };
            self.bar(-w + shift, y, w * 2 + 1, t.accent);
            for sign in [-1, 1] {
                self.bar(sign * (w + 6) - 1, y, 3, mix(t.well, t.ink, 0.65));
            }
        }
        for j in -18..=-14 {
            self.dot(0, j, t.accent);
        }
    }
    fn keys(&mut self) {
        for (x, y) in [(0, -8), (-13, 5), (0, 5), (13, 5)] {
            let c = if y < 0 { self.t.accent } else { self.t.ink };
            for j in -5i32..=6 {
                let r = if j.abs() >= 5 { 4 } else { 5 };
                self.bar(
                    x - r,
                    y + j,
                    r * 2 + 1,
                    if j > 3 { mix(c, self.t.well, 0.56) } else { c },
                );
            }
            for i in -2i32..=2 {
                let sign = if x < 0 || y < 0 { 1 } else { -1 };
                let d = (i.abs() - 1) * sign;
                let (dx, dy) = if x == 0 { (i, d) } else { (d, i) };
                self.dot(x + dx, y + dy - 1, self.t.paper);
            }
        }
    }
    fn emblem(&mut self, glyph: Glyph, ink: Ink) {
        let q = (self.age / 0.46).clamp(0., 1.);
        let leap = (4. * (q * std::f32::consts::PI).sin()).round();
        self.p.glyph(
            glyph,
            self.x,
            self.y - (2. + leap) * self.u,
            27. * self.u,
            ink,
        );
        for (i, w) in [13, 8, 4].into_iter().enumerate() {
            self.bar(
                -w,
                14 + 2 * i as i32,
                w * 2 + 1,
                mix(self.t.well, ink, 0.48 - 0.123 * i as f32),
            );
        }
    }
}
pub(super) fn paint(p: &mut Canvas, t: Theme, r: Rect, selection: Option<(Id, Glyph)>, age: f32) {
    let u = ((r.w / 58.).min(r.h / 46.) * p.scale).floor().max(1.) / p.scale;
    let mut s = Stamp {
        p,
        x: r.cx(),
        y: r.cy(),
        u,
        age,
        t,
    };
    let (key, glyph) = selection.unwrap_or((0, Glyph::Cat));
    if key == LIGHT || matches!(glyph, Glyph::Sunrise) {
        s.sunrise();
        return;
    }
    s.stars();
    match key {
        FOCUS_TIMER => s.moon(),
        QUIET_HOURS | 0 => s.cloud(),
        KEYBOARD_VIEW => s.keys(),
        ACCENT..=26 => {
            let (_, a, b) = PALETTE[(key - ACCENT) as usize];
            s.emblem(glyph, if t.dark() { a } else { b })
        }
        _ => s.emblem(glyph, t.accent),
    }
}
