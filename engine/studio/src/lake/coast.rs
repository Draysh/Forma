//! Deterministic short films. A thumbnail and a paused frame use the same scene.
use super::*;
use std::collections::VecDeque;
const W: i32 = 288;
const SEA: i32 = 80;
#[derive(Default)]
pub struct Frames {
    tiles: VecDeque<([u32; 6], tiny_skia::Pixmap)>,
    bytes: usize,
}
impl Frames {
    pub fn draw(&mut self, p: &mut Canvas, r: Rect, clip: u32, frame: u32, radius: f32) {
        // Preserve the pixel aspect ratio at every thumbnail and strip size.
        // Center the crop between the boat and headland.
        let ratio = r.w / r.h;
        let width = (ratio * H as f32).round().clamp(1., W as f32) as i32;
        let height = (W as f32 / ratio).round().clamp(1., H as f32) as i32;
        // Round shared boundaries together to avoid seams between film cells.
        let r = if radius == 0. {
            let snap = |v: f32| (v * p.scale).round() / p.scale;
            forma_engine::rect(
                snap(r.x),
                snap(r.y),
                snap(r.right()) - snap(r.x),
                snap(r.bottom()) - snap(r.y),
            )
        } else {
            r
        };
        let key = [
            clip,
            frame,
            width as u32,
            height as u32,
            (r.w * p.scale).round() as u32,
            (r.h * p.scale).round() as u32,
        ];
        if let Some(i) = self.tiles.iter().position(|(k, _)| *k == key) {
            let hit = self.tiles.remove(i).unwrap();
            World::blit_panel(p, r, radius, &hit.1);
            self.tiles.push_front(hit);
            return;
        }
        let w = &scene(clip, frame as f32 / 24.);
        let cropped;
        let w = if width < W - 1 || height < H - 1 {
            let x = if clip.is_multiple_of(4) {
                ((W - width) * 3 / 5).min(78)
            } else {
                (W - width) / 2
            };
            let y = (H - height) / 2;
            let mut cells = Vec::with_capacity((width * H) as usize);
            for j in 0..H {
                let start = ((y + j * height / H) * W + x) as usize;
                cells.extend_from_slice(&w.pixels[start..start + width as usize])
            }
            cropped = World {
                w: width,
                pixels: cells,
            };
            &cropped
        } else {
            w
        };
        let tile = w.scaled_panel(p, r);
        World::blit_panel(p, r, radius, &tile);
        const LIMIT: usize = 8 * 1024 * 1024;
        if tile.data().len() <= LIMIT {
            self.bytes += tile.data().len();
            self.tiles.push_front((key, tile));
            while self.bytes > LIMIT || self.tiles.len() > 36 {
                self.bytes -= self.tiles.pop_back().unwrap().1.data().len();
            }
        }
    }
}
const PALETTES: [[Ink; 8]; 6] = [
    [
        0x524181, 0xec6d73, 0xffcb82, 0xfff3bd, 0x986084, 0x543961, 0x261d40, 0x17142e,
    ],
    [
        0x0e1845, 0x4e61b7, 0xea9dc4, 0xfff4df, 0x63539e, 0x373679, 0x1e2250, 0x121436,
    ],
    [
        0x12354b, 0x3a9c9b, 0xffe6a5, 0xfff6d2, 0x518898, 0x245574, 0x163252, 0x0e1e32,
    ],
    [
        0x523779, 0xc582bd, 0xffccaf, 0xfff4dc, 0xa36aac, 0x654382, 0x392952, 0x201836,
    ],
    [
        0x352861, 0x6a6ec2, 0x84e3df, 0xe9fff4, 0x506cb1, 0x394780, 0x212256, 0x19163b,
    ],
    [
        0x7d385a, 0xff8552, 0xffde90, 0xfff5c5, 0xbf5262, 0x7c314e, 0x431d3a, 0x241733,
    ],
];
fn fir(b: &mut World, x: i32, y: i32, h: i32, color: Ink) {
    for j in 0..h {
        let d = (j * 3 / 10 - (j % 5) / 2).max(0);
        b.bar(x - d, y - h + j, d * 2 + 1, 1, color);
    }
}
fn scene(clip: u32, time: f32) -> World {
    let seed = clip as i32 * 89;
    let kind = clip % 4;
    let [high, low, sky, sun, haze, ridge, shade, ink] = PALETTES[(clip % 6) as usize];
    let mut b = World {
        w: W,
        pixels: vec![0; (W * H) as usize],
    };
    let sx = [96, 195, 147, 65][kind as usize] + (rand(seed) * 31.) as i32 - 12;
    let sy = if kind == 1 {
        32
    } else {
        46 + (time * 1.1) as i32
    };
    for y in 0..SEA {
        let q = y as f32 / 70.;
        let col = if q < 0.6 {
            mix(high, low, q / 0.6)
        } else {
            mix(low, sky, (q - 0.6) / 0.4)
        };
        b.bar(0, y, W, 1, col);
        for x in sx - 64..sx + 65 {
            let d = ((sx - x).pow(2) + (sy - y).pow(2)) as f32;
            let light = (1. - d.sqrt() / 65.).max(0.);
            let c = if d < if kind == 1 { 167. } else { 310. } {
                sun
            } else {
                mix(col, sky, light * light * 0.75)
            };
            b.pt(x, y, c)
        }
    }
    for i in 1..61 {
        let x = (hash(seed + 13 * i) % W as u32) as i32;
        let y = (hash(-i) % 34) as i32;
        let blink = (time * 2.7 + i as f32 * 3.1).cos() * 0.5 + 0.5;
        b.star(
            x,
            y,
            i32::from(i % 9 == 0 && blink > 0.6),
            mix(b.get(x, y), sun, blink * 0.86),
        )
    }
    for i in 0..28 {
        let x = ((rand(seed + i * 13) * 340. + time * (1. + rand(i) * 2.)) as i32) % 340 - 51;
        let y = (rand(i * 19 + 34) * 45.) as i32 + 17;
        let len = 8 + (hash(i * 151) % 42) as i32;
        let c = mix(b.get(x, y), sky, 0.42);
        b.bar(x, y, len, 1, c);
        if i % 3 == 0 {
            b.bar(x + len / 4, y - 1, len / 2, 1, c);
            b.bar(x + len / 2, y - 2, len / 5, 1, c)
        }
    }
    for x in 0..W {
        let u = (x + seed) as f32;
        let peak = if kind == 2 { 22. } else { 0. };
        let height = (58. + noise(u / 23.) * 18.
            - noise(u / 4.) * 4.
            - peak * (1. - ((x - 78) as f32 / 62.).abs()).max(0.)) as i32;
        b.bar(x, height, 1, SEA - height, haze);
        if height < 53 {
            b.bar(
                x,
                height,
                1,
                (53 - height).min(1 + (noise(u / 6.) * 7.) as i32),
                mix(sky, sun, 0.4),
            )
        }
        let next = (72. + noise(u / 48. + 51.) * 8.
            - noise(u / 10.) * 4.
            - ((x - 130).abs() as f32 * 0.09)) as i32;
        b.bar(x, next, 1, SEA - next, ridge);
    }
    if kind == 1 {
        for i in 0..49 {
            let x = i * 6;
            let y = 32 + (hash(i * 71 + seed) % 40) as i32;
            let c = mix(shade, ridge, rand(seed + i));
            b.bar(x, y, 7, SEA - y, c);
            if i % 6 == 0 {
                b.bar(x + 3, y - 9, 1, 10, c);
                b.pt(x + 3, y - 10, sun)
            }
            for j in (y + 2..SEA).step_by(4) {
                for k in 0..2 {
                    if rand(j * 79 + x + k) > 0.42 {
                        b.bar(x + 1 + k * 3, j, 2, 1, mix(sun, low, rand(j * 117 + x + k)))
                    }
                }
            }
        }
    } else {
        for i in 0..70 {
            let x = (hash(i * 51 + seed) % W as u32) as i32;
            if x > 74 && x < 185 {
                continue;
            }
            let h = 8 + (hash(x) % if kind == 2 { 47 } else { 15 }) as i32;
            fir(&mut b, x, 82, h, shade);
        }
    }
    for y in SEA..H {
        let d = y - SEA;
        let jitter = (noise(y as f32 * 1.21 + time) * 10.) as i32 - 5;
        for x in 0..W {
            let base = b.get(x + jitter, SEA - 1 - d);
            let color = mix(base, shade, 0.18 + 0.52 * d as f32 / 48.);
            b.pt(x, y, color)
        }
        for k in 0..18 {
            let x = ((rand(k * 899 + y * 29 + seed) * 304. + time * 3.) as i32 % 304) - 12;
            let light = rand(47 * k + y) > 0.45;
            b.bar(
                x,
                y,
                2 + (hash(k + y) % 10) as i32,
                1,
                mix(b.get(x, y), if light { sky } else { ink }, 0.18),
            )
        }
        if d % 3 != 0 {
            let u = sx + jitter + (hash(y) % 16) as i32 - 8;
            b.bar(u, y, 2 + (hash(y) % 17) as i32, 1, mix(sun, sky, rand(d)));
        }
    }
    if kind == 0 {
        // Banded light station and keeper's cottage, built on the same nine-bit grid as the glyphs.
        for x in 180..W {
            let top = (64. + (216 - x).max(0) as f32 * 0.81
                - noise(x as f32 / 7.) * 4.
                - (x - 252).max(0) as f32 * 0.43) as i32;
            let end = 91 + (x - 180) / 8;
            b.bar(x, top, 1, end - top, shade);
            b.bar(x, top + 2, 1, end - top - 2, ink);
            if hash(x) % 4 == 1 {
                b.bar(x, top + 2, 1, 2 + (hash(x + 11) % 9) as i32, shade)
            }
        }
        let cx = 223;
        for j in 0..37 {
            let w = 4 + j / 10;
            let c = if (j / 9) % 2 == 0 { sun } else { 0xe85242 };
            b.bar(cx - w, 29 + j, 2 * w + 1, 1, c);
            b.bar(cx + 1, 29 + j, w, 1, mix(c, shade, 0.55));
        }
        for j in [32, 48, 59] {
            b.bar(cx - 1, j, 2, 4, shade)
        }
        b.bar(cx - 8, 28, 17, 3, ink);
        b.bar(cx - 5, 20, 11, 8, ink);
        b.bar(cx - 4, 21, 9, 6, sun);
        for j in 0..6 {
            b.bar(cx - 7 + j, 19 - j, 15 - 2 * j, 1, ink)
        }
        b.bar(cx, 10, 1, 7, ink);
        let sweep = (time * 1.45).cos();
        let reach = (91. * sweep.abs()).round() as i32;
        for x in 7..reach {
            let u = cx + x * sweep.signum() as i32;
            for dy in -(x / 12)..=x / 12 {
                let y = 24 + dy;
                b.pt(
                    u,
                    y,
                    mix(
                        b.get(u, y),
                        sun,
                        (1. - x as f32 / reach as f32) * 0.55 * sweep.abs(),
                    ),
                )
            }
        }
        b.star(cx, 24, 2, sun);
        b.bar(235, 53, 21, 11, sun);
        for j in 0..7 {
            b.bar(232 + j, 52 - j, 27 - j * 2, 1, shade)
        }
        b.bar(239, 56, 4, 8, shade);
        b.bar(247, 55, 5, 5, 0xe97249);
        for x in [263, 272, 278, 285] {
            fir(&mut b, x, 63, 18 + (hash(x) % 27) as i32, ink)
        }
    }
    if kind == 3 {
        for (x, y, k) in [(129, 29, 14), (196, 47, 8), (156, 58, 4)] {
            let u = x + (time * 2.4) as i32;
            let v = y + (3. * (time + x as f32).sin()) as i32;
            for i in -k..k + 4 {
                let width = ((k * k - i * i).max(0) as f32).sqrt() as i32;
                for dx in -width..=width {
                    b.pt(
                        u + dx,
                        v + i,
                        if dx.abs() < width / 3 || dx.abs() > width * 4 / 5 {
                            0xe85242
                        } else {
                            sun
                        },
                    )
                }
            }
            b.bar(u - 2, v + k + 2, 5, 4, shade);
        }
    } else {
        let u = 21 + (time * 14.) as i32;
        let v = 95 + (1.2 * (time * 3.).sin()) as i32;
        for i in 0..4 {
            b.bar(u - 13 + i, v + i, 27 - i * 2, 1, ink)
        }
        b.bar(u, v - 27, 1, 27, ink);
        for i in 0..22 {
            let w = (i * 5 / 9).max(1);
            b.bar(u - w - 1, v - 24 + i, w, 1, sun);
            if i > 5 {
                b.bar(u + 2, v - 24 + i, w - 2, 1, sky)
            }
        }
        b.bar(u, v - 27, 6, 2, 0xff573f);
        b.bar(u - 22, v + 4, 30, 1, sky);
        b.bar(u - 32, v + 6, 21, 1, mix(low, sky, 0.5));
    }
    for j in 0..4 {
        let x = (179. - time * 8.) as i32 + j * 10;
        let y = 21 + (hash(j + 1) % 12) as i32;
        let dy = (time * 4. + j as f32).cos().round() as i32;
        b.pt(x, y, ink);
        for d in [-1, 1] {
            b.pt(x + d, y - 1, ink);
            b.pt(x + d * 2, y - 1 + dy, ink)
        }
    }
    for x in 0..W {
        let h = (35 - x).max(0) * 2 / 3 + (x - 234).max(0) / 2 + (noise(x as f32 / 7.) * 5.) as i32;
        b.bar(x, H - h, 1, h, ink)
    }
    for x in [2, 13, 28, 266, 281] {
        fir(&mut b, x, H, 15 + (hash(x) % 29) as i32, ink)
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    use forma_engine::{rect, Fonts, Surface};

    #[test]
    fn cached_frames_follow_crop_scale_and_clip_and_stay_bounded() {
        let fonts = Fonts::default();
        let mut frames = Frames::default();
        let mut image = Surface::new(970, 610).unwrap();
        let mut draw = |frames: &mut Frames, scale, r, clip, frame, radius| {
            image.data_mut().fill(0);
            let mut canvas = Canvas {
                pixels: &mut image,
                fonts: &fonts,
                scale,
            };
            frames.draw(&mut canvas, r, clip, frame, radius);
            image.clone()
        };
        let r = rect(2., 2., 480., 300.);
        for frame in 0..12 {
            draw(&mut frames, 2., r, 0, frame, 16.);
            let allocated: usize = frames.tiles.iter().map(|(_, tile)| tile.data().len()).sum();
            assert_eq!(frames.bytes, allocated);
            assert!(allocated <= 8 * 1024 * 1024);
        }
        // A hit may need a different position or corner mask. Thumbnails can
        // also change crop at the same physical size after fractional snapping.
        for (scale, bounds, clip, radius) in [
            (2., rect(4., 4., 480., 300.), 0, 2.),
            (1., r, 0, 0.),
            (1., r, 1, 16.),
            (1.25, rect(1.3, 1.3, 99.7, 66.), 0, 0.),
            (1.25, rect(1.3, 1.3, 100.1, 66.), 0, 0.),
        ] {
            let expected = draw(&mut Frames::default(), scale, bounds, clip, 11, radius);
            for _ in 0..2 {
                let actual = draw(&mut frames, scale, bounds, clip, 11, radius);
                assert!(expected.data() == actual.data());
            }
        }
    }
}
