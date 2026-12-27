//! A rooftop at blue hour. The foreground stays on one square grid.
use super::*;
const W: i32 = 192;
const SHORE: i32 = 89;
pub(crate) fn draw(p: &mut Canvas, r: Rect, accent: Ink, layers: [f32; 7], time: f32, jump: f32) {
    let [moon, windows, stars, clouds, ripple, rain, flies] = layers;
    let mut b = World {
        w: W,
        pixels: vec![0; (W * H) as usize],
    };
    let night = 0x0b0c1a;
    let pearl = mix(accent, 0xfffbef, 0.84);
    let gold = 0xffd49d;
    for y in 0..SHORE {
        let t = y as f32 / SHORE as f32;
        let sky = mix(night, accent, 0.08 + 0.78 * t);
        for x in 0..W {
            let d = (((x - 127).pow(2) + (y - 37).pow(2)) as f32).sqrt();
            let c = mix(sky, pearl, (1. - d / 55.).max(0.).powi(2) * moon * 0.78);
            b.pt(x, y, mix(c, gold, (t - 0.58).max(0.) * 0.8));
        }
    }
    for i in 0..146 {
        let x = (hash(i * 63 + 9) % W as u32) as i32;
        let y = 4 + (hash(i * 43 + 87) % 51) as i32;
        if rand(i + 71) > stars {
            continue;
        }
        let a = 0.65 + 0.25 * (time * 2.7 + i as f32).sin();
        b.star(
            x,
            y,
            if i % 17 == 0 { 1 } else { 0 },
            mix(b.get(x, y), pearl, a),
        );
    }
    for y in -16..=16 {
        for x in -16..=16 {
            if x * x + y * y <= 16 * 16 {
                let c = if (x - 6) * (x - 6) + (y + 6) * (y + 6) < 22
                    || (x + 5) * (x + 5) + (y - 7) * (y - 7) < 8
                {
                    mix(pearl, accent, 0.20)
                } else {
                    pearl
                };
                b.pt(127 + x, 37 + y, mix(b.get(127 + x, 37 + y), c, moon));
            }
        }
    }
    for (i, (x, y, len)) in [
        (17, 24, 31),
        (104, 48, 28),
        (151, 18, 17),
        (42, 41, 33),
        (3, 50, 24),
        (120, 56, 41),
    ]
    .into_iter()
    .enumerate()
    {
        let x = x + (time * 0.48 + i as f32).sin().mul_add(3., 0.).round() as i32;
        for u in 0..len {
            let h = (noise(u as f32 / 6. + x as f32) * 5.).round() as i32;
            for k in 0..=h {
                let c = b.get(x + u, y - k);
                b.pt(
                    x + u,
                    y - k,
                    mix(c, if k == 0 { pearl } else { accent }, clouds * 0.58),
                );
            }
        }
        b.bar(
            x + 7,
            y + 3,
            len / 2,
            1,
            mix(b.get(x + 7, y + 3), pearl, clouds * 0.5),
        );
    }
    for j in 0..3 {
        for x in 0..W {
            let y = 54 + j * 8 + (noise(x as f32 / 25. + j as f32 * 143.) * 20.).round() as i32;
            b.bar(
                x,
                y,
                1,
                SHORE - y,
                mix(night, accent, 0.46 - j as f32 * 0.12),
            );
        }
    }
    for j in 0..2 {
        let mut x = 0;
        while x < W {
            let seed = 381 * j + x;
            let w = 6 + (hash(seed + 2) % 10) as i32;
            let d = ((x - 121).abs() as f32 / 50.).min(1.);
            let h = (6. + (5. + rand(seed + 4) * 31.) * d) as i32;
            let top = SHORE - h + 6 * j;
            let color = mix(
                night,
                accent,
                0.19 - 0.135 * j as f32 + rand(seed + 17) * 0.065,
            );
            b.bar(x, top, w, SHORE - top, color);
            b.bar(x + 2, top - 2, w / 2, 2, color);
            if seed % 3 == 0 {
                b.bar(x + 3, top - 7, 1, 7, color);
            }
            for a in (2..w - 1).step_by(3) {
                for y in (top + 2..SHORE - 1).step_by(4) {
                    let v = rand(y * 199 + x + a);
                    let on = ((windows - v) * 9.).clamp(0., 1.);
                    b.bar(
                        x + a,
                        y,
                        1 + j,
                        2,
                        mix(
                            color,
                            if v < 0.24 { gold } else { pearl },
                            on * (0.39 + 0.54 * rand(y * 17 + x + a)),
                        ),
                    );
                }
            }
            x += w + 1;
        }
    }
    // A slim radio mast with two observation decks.
    for y in 17..SHORE {
        let w = if y < 38 {
            0
        } else {
            1 + ((y - 38) as f32 * 0.061).powi(2) as i32
        };
        b.bar(42 - w, y, 1 + 2 * w, 1, night);
        if w > 3 {
            b.bar(44 - w, y, 2 * w - 3, 1, mix(night, accent, 0.21));
        }
    }
    for (y, width) in [(31, 2), (39, 5), (42, 4), (56, 7), (59, 6)] {
        b.bar(42 - width, y, 2 * width + 1, 3, night);
        b.bar(
            43 - width,
            y + 1,
            2 * width - 1,
            1,
            mix(night, gold, windows),
        );
    }
    b.star(
        42,
        16,
        1,
        mix(night, gold, windows * (0.8 + 0.2 * (time * 4.).sin())),
    );
    for y in SHORE..H {
        let j = y - SHORE;
        for x in 0..W {
            let q = (j as f32 * 0.47 + time * 2. + x as f32 * 0.09).sin();
            let shift = (ripple * 8. * (q + noise(x as f32 / 5. + j as f32) - 0.5)).round() as i32;
            let c = b.get(x + shift, SHORE - 1 - j);
            let reflected = mix(night, c, 0.72 - j as f32 * 0.013);
            let tint = if (x + shift - 127).abs() < 4 + j / 2 {
                pearl
            } else {
                accent
            };
            let glint = (noise(x as f32 / 5. + y as f32 * 173. + time * 0.65) - 0.72).max(0.)
                * ripple
                * 2.5;
            b.pt(x, y, mix(reflected, tint, glint * moon));
        }
    }
    // A roof, a railing and a small spectator.
    b.bar(0, 115, 91, 16, night);
    b.bar(0, 114, 92, 2, mix(night, accent, 0.24));
    for x in (4..90).step_by(13) {
        b.bar(x, 98, 2, 17, night);
    }
    b.bar(0, 98, 85, 2, night);
    b.bar(0, 97, 85, 1, mix(night, accent, 0.32));
    b.bar(40, 109, 40, 9, night);
    b.bar(39, 108, 42, 2, mix(night, accent, 0.36));
    b.cat(
        60,
        108,
        time,
        jump,
        [0xfff0d7, mix(accent, 0xffd89e, 0.42), accent],
    );
    // A small heart drifts away as the cat lands.
    if jump > 0.15 && jump < 0.92 {
        let q = (jump - 0.15) / 0.77;
        let y = 83 - (q * 11.).round() as i32;
        for (j, mask) in [0b01010, 0b11111, 0b11111, 0b01110, 0b00100]
            .into_iter()
            .enumerate()
        {
            for i in 0..5 {
                if mask & (1 << i) != 0 {
                    let x = 66 + i;
                    let y = y + j as i32;
                    b.pt(x, y, mix(b.get(x, y), gold, ((1. - q) * 4.).min(1.)));
                }
            }
        }
    }
    for i in 0..34 {
        let x = (rand(i + 91) * W as f32 + time.sin() * 3.).round() as i32;
        let y = (rand(i + 27) * 29. + 94. + (time + i as f32).cos() * 3.).round() as i32;
        if rand(i + 409) < flies {
            b.star(
                x,
                y,
                0,
                mix(
                    b.get(x, y),
                    gold,
                    0.67 + 0.32 * (time * 2. + i as f32).sin(),
                ),
            );
        }
    }
    for i in 0..(rain * 360.) as i32 {
        let y = ((rand(i + 74) * 146. + time * 60.) % 146.) as i32 - 8;
        let x = (hash(i + 37) % 205) as i32 - y / 10;
        b.bar(x, y, 1, 3, mix(b.get(x, y), pearl, 0.26));
    }
    b.panel(p, r);
}
