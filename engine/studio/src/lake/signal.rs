//! The observatory receiver shares the integer pixel grid of the lake scenes.
use super::*;
use forma_engine::Theme;
const W: i32 = 192;

fn line(b: &mut World, (x, y): (i32, i32), (u, v): (i32, i32), c: Ink) {
    let n = (x - u).abs().max((y - v).abs()).max(1);
    for i in 0..=n {
        b.pt(
            x + ((u - x) as f32 * i as f32 / n as f32).round() as i32,
            y + ((v - y) as f32 * i as f32 / n as f32).round() as i32,
            c,
        )
    }
}
fn dish(b: &mut World, tint: Ink, value: f32, power: f32, age: f32) {
    let steel = mix(0x242530, tint, 0.18);
    let rim = mix(tint, 0xfffcfa, 0.82);
    let dark = 0x11121b;
    let x = 119;
    for j in 0..20 {
        let d = 4 + j / 3;
        b.bar(x - d, 76 + j, 2 * d + 1, 1, dark);
        b.bar(x - d, 76 + j, 3, 1, steel);
        b.pt(x - d, 76 + j, tint);
    }
    b.bar(x - 13, 92, 27, 5, dark);
    b.bar(x - 13, 92, 27, 1, steel);
    b.bar(x - 3, 94, 5, 1, mix(steel, 0xffda92, power));
    let a = 0.16 + value * 0.009;
    let (sn, cs) = a.sin_cos();
    let at = |u: f32, v: f32| {
        (
            x + (u * cs + v * sn).round() as i32,
            78 + (v * cs - u * sn).round() as i32,
        )
    };
    // Inverse mapping keeps the curved interior closed at every elevation.
    for y in 21..87 {
        for i in 60..166 {
            let u = (i - x) as f32 * cs - (y - 78) as f32 * sn;
            let v = (y - 78) as f32 * cs + (i - x) as f32 * sn;
            let q = (u / 33.).powi(2);
            if q > 1. {
                continue;
            }
            let edge = (1. - q).sqrt() * 5.;
            let hull = -19. * q;
            if v < -19. - edge || v > hull {
                continue;
            }
            let c = if v < -18. + edge {
                if v < -17.8 - edge || v > -20.5 + edge {
                    rim
                } else {
                    mix(tint, 0xfffbf3, 0.38 + u / 105.)
                }
            } else if v > hull - 1.6 {
                dark
            } else {
                let panel = ((u + 33.) / 6.6).floor();
                let lit = (1. - u / 33.) * 0.31 + (v + 19.) / 65.;
                mix(
                    steel,
                    tint,
                    lit * if panel as i32 % 2 == 0 { 0.95 } else { 0.68 },
                )
            };
            b.pt(i, y, c)
        }
    }
    let tip = at(0., -40.);
    for u in [-26., 0., 26.] {
        line(b, at(u, -18.), tip, dark);
        line(b, at(u - 1., -18.), (tip.0 - 1, tip.1), rim);
    }
    b.bar(tip.0 - 2, tip.1 - 2, 5, 5, dark);
    b.bar(tip.0 - 1, tip.1 - 2, 3, 3, mix(steel, 0xffab8b, power));
    b.pt(tip.0 - 1, tip.1 - 2, rim);
    if power > 0.1 && age < 1.6 {
        for i in 0..3 {
            let f = (age * 0.85 - i as f32 * 0.16).clamp(0., 1.);
            let radius = 6. + f * 21.;
            for k in -20..=20 {
                let angle = k as f32 * 0.029;
                let (i, j) = at(radius * angle.sin(), -40. - radius * angle.cos());
                b.pt(
                    i,
                    j,
                    mix(b.get(i, j), rim, power * (std::f32::consts::PI * f).sin()),
                )
            }
        }
    }
}
pub(crate) fn draw(p: &mut Canvas, r: Rect, t: Theme, freq: f32, power: f32, age: f32) {
    let mut b = World {
        w: W,
        pixels: vec![0; (W * H) as usize],
    };
    let tint = if t.dark() {
        t.accent
    } else {
        mix(t.accent, 0xffffff, 0.45)
    };
    let base = mix(0x080912, tint, 0.07);
    let sky = mix(0x242536, tint, 0.61);
    let dusk = mix(0xffbf93, tint, 0.40);
    for j in 0..H {
        let c = if j < 62 {
            mix(base, sky, (j as f32 / 62.).powf(1.7))
        } else {
            mix(sky, dusk, (j - 62) as f32 / 28.)
        };
        b.bar(0, j, W, 1, c);
    }
    // A diagonal band of stars with gaps and knots.
    for i in 0..2300 {
        let x = (rand(i * 53) * W as f32) as i32;
        let y = (76. - x as f32 * 0.48 + (rand(i * 17) + rand(i * 37) - 1.) * 39.) as i32;
        let light = rand(977 + i).powi(4) * 0.46;
        b.pt(x, y, mix(b.get(x, y), tint, light));
    }
    for i in 1..220 {
        let x = (rand(71 * i) * 192.) as i32;
        let y = (rand(73 * i) * 76.) as i32;
        let glow = 0.65 + 0.29 * (age * 4. + i as f32 * 2.).sin();
        b.star(
            x,
            y,
            if i % 39 == 0 { 1 } else { 0 },
            mix(b.get(x, y), 0xfff8ff, glow * rand(i * 349)),
        );
    }
    // A thin illuminated crescent above the pass.
    for y in -13..=13 {
        for x in -13..=13 {
            let q = x * x + y * y;
            if q <= 157 && (x - 5) * (x - 5) + (y + 4) * (y + 4) > 133 {
                b.pt(x + 39, y + 28, 0xffedd7)
            }
        }
    }
    for i in 0..24 {
        let x = (rand(11 + i) * 190.) as i32;
        let y = 60 + (rand(90 + i) * 23.) as i32;
        let color = mix(b.get(x, y), 0xffcdac, 0.38);
        b.bar(x, y, 4 + (rand(i) * 23.) as i32, 1, color);
        b.bar(x + 4, y - 1, 8, 1, color);
    }
    for (layer, strength) in [0.52, 0.34, 0.19, 0.08].into_iter().enumerate() {
        let rock = mix(0x131420, sky, strength);
        for x in 0..W {
            let n = x as f32 + layer as f32 * 111.;
            let rough = noise(n / 23.) * 18. + noise(n / 7.) * 5. + noise(n / 3.) * 2.;
            let y = 88 + layer as i32 * 7 - (rough * if layer == 3 { 0.5 } else { 1. }) as i32;
            b.bar(x, y, 1, H - y, rock);
            if layer < 2 && rough > 13. {
                b.bar(
                    x,
                    y,
                    1,
                    ((rough - 12.) * rand(x * 2)).round() as i32,
                    mix(rock, dusk, 0.48),
                );
            }
        }
    }
    let ground = 0x080910;
    for x in 0..W {
        let y = (95. + (x - 116).abs() as f32 * 0.13 + noise(x as f32 / 13.) * 3.) as i32;
        b.bar(x, y, 1, H - y, ground);
        if !(42..153).contains(&x) && x % 4 == 0 {
            b.pine(x, y + 3, (rand(x * 47) * 17.) as i32 + 10, ground)
        }
    }
    for (x, h) in [(0, 44), (15, 30), (25, 23), (189, 55), (180, 43), (167, 30)] {
        b.pine(x, 110, h, ground)
    }
    // A ridge and scattered lights extend under the glass.
    for j in 0..10 {
        b.bar(41 - j * 2, 98 + j, 29 + j * 4, 1, ground)
    }
    // Receiver station. Its instrument windows share the dish power state.
    let steel = mix(ground, tint, 0.20);
    b.bar(42, 97, 27, 1, steel);
    b.bar(44, 89, 23, 8, ground);
    b.bar(43, 88, 25, 1, steel);
    b.bar(46, 85, 6, 3, ground);
    b.bar(63, 74, 1, 14, ground);
    b.pt(63, 74, mix(ground, tint, power));
    for x in [46, 50, 54, 58, 62] {
        b.bar(x, 91, 3, 2, mix(steel, 0xffcc97, power));
    }
    for i in 0..110 {
        let x = (rand(i + 61) * W as f32) as i32;
        let y = 104 + (rand(i * 97) * 17.) as i32;
        let glow = if i % 3 == 0 { tint } else { 0xffb871 };
        b.bar(x, y, 1 + i % 3, 1, mix(ground, glow, power * rand(172 + i)));
    }
    dish(&mut b, tint, freq, power, age);
    b.panel_radius(p, r, t.design.radius(25.));
}
