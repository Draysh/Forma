//! A single device-pixel lattice keeps the silhouette intact at fractional scales.
use super::*;
pub(super) struct Gesture {
    pub age: f32,
    pub tilt: f32,
    pub hover: f32,
    pub hop: f32,
}

// Slow the same springs used by the controls so the differences can be seen.
// Contact winds up the hop. Release lifts, then glide returns to the shadow.
pub(super) fn hop(feel: Feel, age: f32) -> f32 {
    let press = 8. / feel.contact.stiffness.sqrt();
    let rise = 6. / feel.release.stiffness.sqrt();
    let dip = feel.contact.sample(age.min(press) * 0.5);
    let lift = feel.release.sample((age - press).max(0.) * 0.5);
    let land = feel.glide.sample((age - press - rise).max(0.) * 0.5);
    (dip - (1. + dip) * lift) * (1. - land)
}

pub(super) fn paint(p: &mut Canvas, r: Rect, t: Theme, colors: (Ink, Ink), gesture: Gesture) {
    let Gesture {
        age,
        tilt,
        hover,
        hop,
    } = gesture;
    let (source, ink) = colors;
    let u = ((r.w / 58.).min(r.h / 51.) * p.scale).floor().max(1.);
    let cx = (r.cx() * p.scale - u * 0.5).round() + u * 0.5;
    let cy = (r.cy() * p.scale - u * 0.5).round() + u * 0.5;
    let scale = p.scale;
    let mut dot = |x: i32, y: i32, c: Ink| {
        p.pixel(
            (cx + x as f32 * u) / scale,
            (cy + y as f32 * u) / scale,
            u / scale,
            c,
        )
    };
    let shine = if t.dark() { 0xfaf8ff } else { 0xffffff };
    let rim = mix(t.ink, t.accent, 0.42);
    let glass = mix(t.paper, t.accent, if t.dark() { 0.21 } else { 0.12 });
    let shadow = mix(t.accent, t.paper, 0.74);
    let head = mix(ink, shine, 0.47);
    let base = mix(ink, 0x15132b, 0.44);
    let wave = (age * 15.).sin() * (-age * 4.4).exp();
    let bob = (wave * 2. + hop * 3.).round().clamp(-3., 3.) as i32;
    let lift = (hover * 1.6).round() as i32;
    for (j, w) in [13i32, 18, 14].into_iter().enumerate() {
        for i in -w..=w {
            let d = if i.abs() < 9 && j == 0 { 0.24 } else { 0.68 };
            dot(i, 20 + j as i32, mix(shadow, t.paper, d))
        }
    }
    // Stopper and lip.
    for y in -21..=-11 {
        let w: i32 = match y {
            -21 => 5,
            -20..=-18 => 6,
            -17 => 7,
            -16..=-15 => 8,
            -14 => 7,
            _ => 5,
        };
        for x in -w..=w {
            let color = match y {
                -21 => rim,
                -20..=-18 if x == -5 || x == -4 => head,
                -20..=-18 if x >= 4 || y == -18 => base,
                -20..=-18 => t.accent,
                -17 => shine,
                -16..=-15 if x == -6 || x == -5 => shine,
                -16..=-15 if x.abs() == 8 => rim,
                -16..=-15 => mix(glass, rim, 0.4),
                -14 => mix(glass, rim, 0.82),
                _ if x.abs() == 5 => rim,
                _ if x == -3 => mix(glass, shine, 0.72),
                _ if x == 3 => mix(glass, t.accent, 0.48),
                _ => glass,
            };
            let dy = if y < -17 {
                // Leave one grid cell above the stopper even at full lift.
                (-lift - (wave.max(0.) * 7.).round() as i32).max(-3 - bob)
            } else {
                0
            };
            dot(x, y + bob + dy, color)
        }
    }
    let widths: [i32; 30] = [
        7, 9, 11, 12, 13, 14, 15, 15, 16, 16, 16, 17, 17, 17, 17, 17, 17, 17, 17, 16, 16, 16, 15,
        15, 14, 13, 12, 10, 8, 5,
    ];
    for (row, &w) in widths.iter().enumerate() {
        let y = row as i32 - 10;
        let edge = if row + 1 == widths.len() {
            -1
        } else if row < 12 {
            widths
                .get(row.wrapping_sub(1))
                .copied()
                .unwrap_or(5)
                .min(w - 1)
        } else {
            widths[row + 1].min(w - 1)
        };
        for x in -w..=w {
            let a = x.abs();
            let top = (-1.5
                + (x as f32 * 0.23 + 0.6).sin() * 1.25
                + (tilt + hop * 0.6) * x as f32 * 0.28
                + wave * (x as f32 * 0.3 - age * 5.).sin() * 5.)
                .round() as i32;
            // The new pigment rolls over the previous fill in a single crest.
            let front = age * 85. - 5. + (x as f32 * 0.19 - age * 7.).sin() * 2.5;
            let amount = ((front - y as f32) * 0.28 + 0.5).clamp(0., 1.);
            let ink = mix(source, ink, amount);
            let base = mix(ink, 0x15132b, 0.44);
            let mut c = if y < top {
                if a > w - 4 {
                    mix(glass, rim, 0.25)
                } else {
                    glass
                }
            } else if y == top {
                mix(ink, shine, 0.47)
            } else if y == top + 1 {
                mix(ink, shine, 0.21)
            } else if a > w - 4 || y >= 16 {
                base
            } else if a > w - 6 && x > 0 || y >= 14 {
                mix(ink, base, 0.47)
            } else {
                ink
            };
            if a > edge {
                c = if x < 0 && y < 1 { shine } else { rim }
            } else if a == w - 1 || y == 18 {
                c = mix(glass, rim, 0.43)
            } else if x < 0
                && (a == w - 3 || a == w - 4)
                && ((-7..=-3).contains(&y) || (0..=4).contains(&y))
            {
                c = shine
            } else if a == w - 3 && x > 0 && (-6..=5).contains(&y) {
                c = mix(c, shine, 0.62)
            } else if y == 15 && (-7..=-3).contains(&x) {
                c = mix(ink, shine, 0.68)
            }
            dot(x, y + bob, c);
        }
    }
    let ink = mix(source, ink, (age * 85. - 11.) * 0.28 + 0.5);
    let face = if contrast(ink, 0x19142e) > contrast(ink, shine) {
        0x19142e
    } else {
        shine
    };
    let blink = (0.12..0.24).contains(&age);
    for sign in [-1, 1] {
        let x = 5 * sign;
        for i in 0..2 {
            for j in (if blink { 1 } else { 0 })..(if blink { 2 } else { 3 }) {
                dot(x + i * sign, 5 + j + bob, face);
            }
        }
        dot(2 * sign, 8 + bob, face);
        for i in 0..3 {
            dot((7 + i) * sign, 9 + bob, mix(ink, face, 0.26))
        }
    }
    for i in -1..=1 {
        dot(i, 9 + bob, face)
    }
    for (i, (x, y, radius)) in [
        (-23, -8, 2),
        (22, -15, 1),
        (24, 6, 2),
        (-21, 12, 0),
        (-15, -18, 0),
        (16, -10, 0),
        (18, 16, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let phase = (age - 0.058 * i as f32) * 8.;
        let glow = if (0.0..std::f32::consts::PI).contains(&phase) {
            phase.sin()
        } else {
            0.
        };
        let m = radius + (glow * 1.7).round() as i32;
        let c = mix(t.accent, t.ink, glow);
        for j in -m..=m {
            dot(x, y + j, c);
            dot(x + j, y, c);
        }
        if m >= 2 {
            dot(x, y, t.ink)
        }
    }
    for (i, (x, y)) in [(-8, -3), (7, -5), (3, -8), (-1, -4)]
        .into_iter()
        .enumerate()
    {
        let f = ((age - i as f32 * 0.12) * 1.45).clamp(0., 1.);
        let y = y - (f * 5.).round() as i32;
        if f == 1. {
            continue;
        }
        for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            dot(x + dx, y + dy + bob, mix(shine, glass, f))
        }
    }
}
