//! A small mountain lake. All reflections sample the lit scene above the waterline.
use super::*;
use forma_engine::Theme;
const W: i32 = 192;
const SHORE: i32 = 84;
const MOON: i32 = 136;
const HOUSE: i32 = 68;

// A tiered silhouette with a single-pixel tip. Each tier widens in whole cells.
fn spruce(b: &mut World, x: i32, y: i32, h: i32, c: Ink) {
    b.bar(x, y - h, 1, h, c);
    let stride = (h / 7).clamp(3, 8);
    for j in 2..h - 1 {
        let level = j / stride;
        let width = (1. + j as f32 * 0.19 * (0.6 + 0.4 * (j % stride) as f32 / stride as f32))
            .floor() as i32;
        let yy = y - h + j;
        for i in -width..=width {
            b.pt(x + i, yy + i.abs() / 3, c);
            if i.abs() == width && level > 1 && j % stride == stride - 1 {
                b.pt(x + i, yy + i.abs() / 3 + 1, c);
            }
        }
    }
}

fn house(b: &mut World, light: f32, accent: Ink, age: f32) {
    let wall = mix(0x111221, accent, 0.12);
    let wood = mix(0x090b17, accent, 0.045);
    let gold = 0xffce81;
    let trim = mix(0x151527, accent, 0.58);
    let roof = mix(wood, accent, 0.22);
    let k = HOUSE;
    // A long roof plane to the right of a steep gable.
    for j in 0..=26 {
        let w = (j * 3 + 2) / 4;
        b.bar(
            k - w,
            44 + j,
            2 * w + 1,
            1,
            if j % 3 == 1 { wood } else { wall },
        );
        b.bar(k + w, 44 + j, 24, 1, if j % 5 == 1 { wall } else { roof });
        if j == 0 {
            b.bar(k, 44, 24, 1, trim)
        }
    }
    for i in [7, 15, 22] {
        for j in 2..26 {
            b.pt(k + i + j * 3 / 4, 44 + j, wall)
        }
    }
    b.bar(k - 16, 68, 55, 14, wood);
    b.bar(k - 14, 67, 29, 14, wall);
    for j in 0..27 {
        let w = (j * 3 + 2) / 4;
        for sign in [-1, 1] {
            let at = k + w * sign;
            b.bar(at - 2, 44 + j, 5, 1, wood);
            b.bar(at - 1, 43 + j, 2, 1, trim);
        }
    }
    b.bar(k + 16, 69, 28, 2, wood);
    b.bar(k + 16, 69, 28, 1, trim);
    b.bar(k + 15, 43, 5, 15, wall);
    b.bar(k + 14, 42, 7, 2, trim);
    b.bar(k + 19, 44, 1, 13, trim);
    for i in 0..6 {
        let f = (age * 0.52 + i as f32 / 6.).fract();
        let x = k + 17 + (f * 10. + (f * 9.).sin() * 2.).round() as i32;
        let y = 40 - (f * 17.).round() as i32;
        let w = (1. + f * 4.) as i32;
        b.bar(
            x - w,
            y,
            w * 2 + 1,
            2,
            mix(b.get(x, y), 0xfffaff, (1. - f) * light * 0.45),
        );
    }
    // Mullions stay on the same integer grid as the eaves and sill.
    for (i, (x, y, w, h)) in [
        (k - 3, 56, 7, 7),
        (k - 11, 69, 7, 8),
        (k + 4, 69, 7, 8),
        (k + 21, 73, 5, 5),
        (k + 30, 73, 5, 5),
    ]
    .into_iter()
    .enumerate()
    {
        let strength = (light * 1.6 - i as f32 * 0.14).clamp(0., 1.);
        b.bar(x - 1, y - 1, w + 2, h + 2, wood);
        for j in 0..h {
            for u in 0..w {
                if u == w / 2 || j == h / 2 {
                    continue;
                }
                let c = mix(gold, 0xfff5cc, 0.65 * (j as f32 / h as f32));
                b.pt(x + u, y + j, mix(roof, c, strength));
            }
        }
        b.bar(x - 1, y + h, w + 2, 1, mix(roof, gold, strength * 0.61));
    }
    b.bar(k - 2, 71, 5, 10, wood);
    b.pt(k + 1, 77, mix(wall, gold, light));
    b.bar(k - 18, 81, 62, 2, wood);
    b.bar(k - 16, 80, 32, 1, mix(wood, gold, light * 0.32));
    for x in k - 18..k + 17 {
        for y in 55..81 {
            let d = ((x - k) as f32 / 17.).powi(2) + ((y - 72) as f32 / 14.).powi(2);
            let f = (1. - d).max(0.);
            b.pt(x, y, mix(b.get(x, y), gold, 0.22 * f * light));
        }
    }
}

pub(crate) fn draw(
    p: &mut Canvas,
    r: Rect,
    t: Theme,
    brightness: f32,
    light: f32,
    age: f32,
    puff: f32,
) {
    let mut b = World {
        w: W,
        pixels: vec![0; (W * H) as usize],
    };
    let ink = if t.dark() {
        t.accent
    } else {
        mix(t.accent, 0xffffff, 0.40)
    };
    let sun = if t.dark() { 0xfbf7ff } else { 0xfff6d8 };
    let glow = if t.dark() {
        ink
    } else {
        mix(ink, 0xffe6bc, 0.63)
    };
    let high = mix(
        0x090a17,
        ink,
        brightness * if t.dark() { 0.21 } else { 0.88 },
    );
    let low = mix(0x15172f, glow, 0.22 + brightness * 0.78);
    let moon = 46 - (brightness * 24.).round() as i32;
    let moonlight = mix(ink, sun, 0.45 + brightness * 0.55);
    for y in 0..SHORE {
        let v = y as f32 / SHORE as f32;
        let sky = mix(high, low, v * v * (3. - 2. * v));
        for x in 0..W {
            let d = ((x - MOON).pow(2) + (y - moon).pow(2)) as f32;
            let mut color = mix(sky, moonlight, brightness * 0.46 / (1. + d / 359.));
            if d <= 146. {
                color = if d >= 123. {
                    mix(moonlight, ink, 0.22)
                } else {
                    moonlight
                };
                if t.dark()
                    && ((x - MOON + 4).pow(2) + (y - moon - 3).pow(2) < 8
                        || (x - MOON - 5).pow(2) + (y - moon + 5).pow(2) < 6)
                {
                    color = mix(color, ink, 0.26);
                }
            }
            b.pt(x, y, color)
        }
    }
    for i in 0..96 {
        let x = (rand(i + 16) * W as f32) as i32;
        let y = (rand(i + 904) * 52.) as i32;
        if (x - MOON).pow(2) + (y - moon).pow(2) < 245 {
            continue;
        }
        let flash = ((age % 2.) * 5. - (i % 8) as f32 * 0.55)
            .clamp(0., std::f32::consts::PI)
            .sin();
        let k = if t.dark() {
            0.38 + rand(i + 1) * 0.45
        } else {
            0.23
        };
        b.star(
            x,
            y,
            if i % 14 == 1 {
                1 + flash.round() as i32
            } else {
                0
            },
            mix(b.get(x, y), sun, k + flash * 0.25),
        )
    }
    for (i, (x, y, w)) in [
        (8, 26, 38),
        (91, 33, 18),
        (157, 40, 44),
        (114, 48, 25),
        (32, 13, 17),
    ]
    .into_iter()
    .enumerate()
    {
        for j in 0..4 {
            let start = x + (rand(i as i32 * 7 + j) * 12.) as i32;
            let length = w - j * 3;
            b.bar(
                start,
                y - j,
                length,
                1,
                mix(b.get(start, y), glow, 0.27 - j as f32 * 0.035),
            );
        }
    }
    // Broken moonlit ridges and two depths of spruce forest.
    for x in 0..W {
        let rise = |center: i32, h: f32| h - (x - center).unsigned_abs() as f32 * 0.81;
        let peak = rise(19, 34.)
            .max(rise(46, 27.))
            .max(rise(102, 24.))
            .max(rise(177, 37.))
            .max(rise(155, 22.));
        let y = 69 - (peak + noise(x as f32 * 0.38) * 3. + noise(x as f32 / 8.) * 4.) as i32;
        let col = mix(0x171933, ink, 0.15 + brightness * 0.24);
        b.bar(x, y, 1, SHORE - y, col);
        let edge = if x < MOON {
            noise(x as f32 / 6.)
        } else {
            noise(47. - x as f32 / 5.)
        };
        b.bar(
            x,
            y,
            1,
            ((55 - y).max(0) as f32 * edge * 0.45) as i32,
            mix(col, low, 0.46),
        );
        let y = (60. + noise(x as f32 / 14.) * 10. + (x as f32 * 0.051).sin() * 4.) as i32;
        let col = mix(0x0d1023, ink, 0.11 + 0.12 * brightness);
        b.bar(x, y, 1, SHORE - y, col);
        if x % 3 == 0 {
            spruce(&mut b, x, y + 3, 4 + (rand(x + 321) * 11.) as i32, col);
        }
    }
    let pine = mix(0x070916, ink, 0.05);
    for i in 0..51 {
        let x = i * 4;
        let height = (8. + rand(i + 977) * 13. + ((x - 120) as f32 / 21.).powi(2) * 0.59) as i32;
        spruce(&mut b, x, 83, height, mix(pine, ink, 0.085))
    }
    b.bar(0, 81, W, 3, pine);
    house(&mut b, light, ink, age);
    // One warm puff follows the last window lighting up.
    if (0.18..1.35).contains(&puff) {
        let q = (puff - 0.18) / 1.17;
        let y = 38 - (q * 20.).round() as i32;
        let x = HOUSE + 17 + (q * q * 10.).round() as i32;
        let alpha = (q * 7.).min(1.).min((1. - q) * 4.);
        for (j, mask) in [
            0b0110110, 0b1111111, 0b1111111, 0b0111110, 0b0011100, 0b0001000,
        ]
        .into_iter()
        .enumerate()
        {
            for i in 0..7 {
                if mask & (1 << i) != 0 {
                    let (xx, yy) = (x + i - 3, y + j as i32 - 3);
                    b.pt(xx, yy, mix(b.get(xx, yy), 0xffda97, alpha));
                }
            }
        }
    }
    for (x, h) in [
        (0, 44),
        (8, 52),
        (18, 64),
        (31, 39),
        (42, 49),
        (52, 21),
        (110, 19),
        (119, 34),
        (169, 29),
        (181, 50),
        (191, 42),
    ] {
        spruce(&mut b, x, 84, h, pine)
    }
    b.bar(0, 83, W, 1, pine);
    for j in 0..H - SHORE {
        let v = j as f32 / (H - SHORE) as f32;
        for x in 0..W {
            let n = noise(x as f32 / (2. + v * 10.) + j as f32 * 39. + age * 1.6);
            let rip = ((n - 0.5) * (4. + v * 22.)).round() as i32;
            let source = b.get(x + rip, SHORE - 1 - j * 4 / 5);
            let mut c = mix(source, pine, 0.3 + 0.58 * v);
            if n > 0.65 {
                c = mix(c, ink, 0.11 + v * 0.14)
            }
            if (x + rip - MOON).abs() < 2 + j / 3 && n > 0.47 {
                c = mix(c, moonlight, brightness * (0.8 - v * 0.48))
            }
            if (x + rip - HOUSE).abs() < 10 + j / 4 && n > 0.61 {
                c = mix(c, 0xffcd85, light * (0.86 - v * 0.66))
            }
            b.pt(x, SHORE + j, c)
        }
    }
    b.panel(p, r);
}
