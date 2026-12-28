//! Draw once on a fixed pixel grid. The export path keeps the exact same cells.
use super::*;
use crate::postcards::Preset;
const COLORS: [[Ink; 7]; 5] = [
    [
        0x23205d, 0x776aca, 0xff9f9e, 0x665196, 0x383571, 0x171941, 0xffedc4,
    ],
    [
        0x592955, 0xed6650, 0xffd06a, 0xb34850, 0x712e48, 0x301c38, 0xfff6bf,
    ],
    [
        0x0b2548, 0x2685a2, 0xa9efcd, 0x36789d, 0x194263, 0x0b1c3c, 0xe6ffef,
    ],
    [
        0x501e69, 0xb4519c, 0xffccbc, 0x904781, 0x60285d, 0x2d1443, 0xffefe0,
    ],
    [
        0x11162e, 0x343f86, 0x8cabe8, 0x464e86, 0x262953, 0x10142b, 0xebf8ff,
    ],
];
pub fn preview(p: &mut Canvas, r: Rect, c: &Preset, travel: f32, lights: f32, stars: f32) {
    draw(c, travel, lights, stars).panel(p, r)
}
fn still(c: &Preset) -> World {
    draw(c, 0., u8::from(c.lights).into(), u8::from(c.stars).into())
}
pub fn thumbnail(p: &mut Canvas, r: Rect, c: &Preset) {
    still(c).panel(p, r)
}
pub fn pixels(c: &Preset) -> Vec<Ink> {
    still(c).pixels
}
fn draw(c: &Preset, travel: f32, lights: f32, stars: f32) -> World {
    let [upper_sky, sky, edge, far, mid, dark, moon] = COLORS[c.palette];
    let mut b = World {
        w: 320,
        pixels: vec![0; 320 * 128],
    };
    for y in 0..96 {
        let q = (y as f32 / 64.).min(1.);
        let color = if q < 0.56 {
            mix(upper_sky, sky, q / 0.56)
        } else {
            mix(sky, edge, (q - 0.56) / 0.44)
        };
        b.bar(0, y, 320, 1, color);
    }
    if stars > 0. {
        for i in 1..96 {
            let x = (hash(i) % 320) as i32;
            let y = (hash(-i) % 44) as i32;
            let glow = (stars * 2. - x as f32 / 320.).clamp(0., 1.);
            let flash = i % 14 == 0 && (0.32..0.83).contains(&glow);
            b.star(
                x,
                y,
                if flash {
                    2
                } else if i % 14 == 0 {
                    1
                } else {
                    0
                },
                mix(
                    b.get(x, y),
                    moon,
                    if flash {
                        1.
                    } else {
                        glow * (0.28 + rand(i + 8) * 0.7)
                    },
                ),
            );
        }
    }
    for y in -23i32..=23 {
        for x in -23i32..=23 {
            let d = x * x + y * y;
            let (u, v) = (232 + x, 32 + y);
            if d < 125 {
                b.pt(u, v, moon)
            } else if d < 529 {
                b.pt(
                    u,
                    v,
                    mix(b.get(u, v), moon, 0.22 * ((529 - d) / 68) as f32 / 6.),
                )
            }
        }
    }
    for i in 0..26 {
        let x = (hash(i * 3 + 2) % 343) as i32 - 25;
        let y = 17 + (hash(i * 9 + 3) % 38) as i32;
        let ink = mix(b.get(x, y), edge, 0.37);
        b.bar(x, y, 9 + (hash(i) % 38) as i32, 1, ink);
        b.bar(x + 9, y - 1, (hash(i + 33) % 15) as i32, 1, ink);
    }
    for x in 0i32..320 {
        let u = x as f32;
        let jag = noise(u / 3.) * 3. + noise(u / 11.) * 6.;
        let ridge = (52. + noise(u / 33.) * 13. - jag) as i32;
        b.bar(x, ridge, 1, 90 - ridge, mix(edge, far, 0.6));
        let dx = x - 88;
        let peak = 27. + dx.unsigned_abs() as f32 * 0.68 + noise(u / 5.) * 3. + noise(u / 14.) * 5.;
        let y = (58. + noise(u / 49. + 1.) * 13. - jag).min(peak) as i32;
        b.bar(x, y, 1, 96 - y, far);
        if y < 48 {
            for j in y..48 {
                let glow = dx > 0 && noise((u - j as f32 * 0.53) / 4.) + 0.03 * dx as f32 > 0.67;
                let ice = j < 36 + (noise((u + j as f32 * 0.45) / 5.) * 9.) as i32;
                b.pt(
                    x,
                    j,
                    mix(
                        far,
                        moon,
                        match (ice, glow) {
                            (true, true) => 0.88,
                            (true, false) => 0.44,
                            (false, true) => 0.19,
                            _ => 0.,
                        },
                    ),
                );
            }
        }
        let y = (65. + noise(u / 38. + 12.) * 11. - noise(u / 5.) * 3. - (u - 169.).abs() * 0.10)
            as i32;
        b.bar(x, y, 1, 96 - y, mid);
        if hash(x) % 5 == 1 {
            let h = 3 + (hash(x + 70) % 6) as i32;
            for k in 0..h + 3 {
                let rad = k / 3;
                b.bar(x - rad, y - h + k, rad * 2 + 1, 1, mid)
            }
        }
    }
    let gold = 0xffc271;
    for i in 0..110 {
        let x = (hash(i + 71) % 320) as i32;
        let y = 86 - (hash(i + 16) % 16) as i32;
        let col = mix(mid, dark, rand(i));
        b.bar(x, y, 7, 96 - y, col);
        for j in 0..2 {
            for k in 0..3 {
                if rand(i * 23 + j * 7 + k) > 0.42 {
                    b.bar(
                        x + 1 + k * 2,
                        y + 2 + j * 3,
                        1,
                        2,
                        mix(gold, col, rand(400 + i) * 0.7),
                    )
                }
            }
        }
    }
    for y in 92..128 {
        for x in 0..320 {
            let d = y - 92;
            let jitter = hash(y * 421 + x / 5) as i32 % 5;
            let color = mix(mid, sky, 0.66 - d as f32 * 0.016);
            let reflection = b.get(x + jitter, 91 - d / 2);
            let glint = (x - 232 + jitter * 3).abs() < 4 && rand(y) > 0.37;
            b.pt(
                x,
                y,
                if glint {
                    mix(color, moon, rand(y))
                } else {
                    mix(color, reflection, 0.58)
                },
            );
        }
    }
    // Trestles, ballast and slender overhead wires.
    for i in 0..7 {
        let x = 15 + i * 49;
        b.bar(x, 84, 7, 32, dark);
        for j in 0..12 {
            b.bar(x - 12 + j, 84 + j, 31 - j * 2, 1, dark)
        }
        for j in 0..6 {
            b.bar(
                x - (hash(j) % 3) as i32,
                117 + 2 * j,
                8,
                1,
                mix(mid, dark, 0.65),
            )
        }
    }
    b.bar(0, 81, 320, 5, dark);
    b.bar(0, 82, 320, 1, mix(mid, dark, 0.5));
    for x in 0..320 {
        let u = x % 64 - 32;
        b.pt(x, 65 - u * u / 265, dark);
        if u == 0 {
            b.bar(x, 60, 2, 22, dark);
            b.bar(x - 2, 62, 7, 1, dark)
        }
    }
    let start = 18 + (c.position as f32 * 1.78).round() as i32;
    let left = (start + 107 + (travel * 427.).round() as i32).rem_euclid(427) - 107;
    for i in 0..3 {
        let x = left + 36 * i;
        b.bar(x + 2, 79, 31, 2, dark);
        b.bar(x, 70, 35, 9, moon);
        b.bar(x + 1, 69, 32, 1, edge);
        b.bar(x, 76, 35, 2, 0xed5741);
        b.bar(x + 5, 68, 14, 1, dark);
        b.bar(x + 2, 71, 4, 8, mid);
        for j in 0..5 {
            let a = x + 8 + 5 * j;
            b.bar(a, 71, 4, 4, dark);
            // Windows light up from the locomotive toward the tail.
            let lit = (lights * 5. - (14 - i * 5 - j) as f32 / 3.5).clamp(0., 1.);
            if lit > 0. {
                b.bar(a, 72, 4, 3, mix(dark, gold, lit));
                b.bar(a, 72, 4, 2, mix(dark, 0xfff8b4, lit))
            }
        }
        if i == 2 {
            b.bar(x + 32, 71, 3, 4, dark);
            b.bar(x + 35, 74, 1, 5, moon);
            if lights > 0.08 {
                b.star(x + 36, 77, 1, 0xfffcb0)
            }
        }
    }
    for i in 0..30 {
        let x = (hash(i + 36) % 60) as i32;
        b.pine(
            if i % 2 == 0 { x } else { 319 - x },
            134,
            15 + (60 - x) * 4 / 5 + (hash(i) % 23) as i32,
            dark,
        );
    }
    b
}
