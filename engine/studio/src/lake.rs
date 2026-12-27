//! An animated low-resolution landscape. One world pixel stays square at
//! every aspect ratio. Only the distant layers span the full viewport.
use forma_engine::{mix, Canvas, Ink, Rect};
use tiny_skia::PremultipliedColorU8 as Pixel;

fn hash(n: i32) -> u32 {
    let mut x = (n as u32).wrapping_mul(0x9e3779b9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x21f0aaad);
    x ^ (x >> 15)
}
fn rand(n: i32) -> f32 {
    (hash(n) >> 8) as f32 / 16777216.
}
fn noise(x: f32) -> f32 {
    let i = x.floor() as i32;
    rand(i) + (rand(i + 1) - rand(i)) * (x - i as f32)
}
struct World {
    w: i32,
    pixels: Vec<Ink>,
}
const H: i32 = 128;
impl World {
    fn pt(&mut self, x: i32, y: i32, c: Ink) {
        if x >= 0 && x < self.w && (0..H).contains(&y) {
            self.pixels[(y * self.w + x) as usize] = c
        }
    }
    fn get(&self, x: i32, y: i32) -> Ink {
        self.pixels[(y.clamp(0, H - 1) * self.w + x.clamp(0, self.w - 1)) as usize]
    }
    fn bar(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink) {
        let a = x.clamp(0, self.w);
        let b = (x + w).clamp(a, self.w);
        for j in y.max(0)..(y + h).min(H) {
            self.pixels[(j * self.w + a) as usize..(j * self.w + b) as usize].fill(c)
        }
    }
    fn star(&mut self, x: i32, y: i32, d: i32, c: Ink) {
        self.bar(x - d, y, d * 2 + 1, 1, c);
        self.bar(x, y - d, 1, d * 2 + 1, c);
        if d >= 3 {
            self.bar(x - 1, y - 1, 3, 3, c)
        }
    }
    fn pine(&mut self, x: i32, y: i32, h: i32, c: Ink) {
        self.bar(x - h / 42, y - h, 1 + 2 * (h / 42), h, c);
        for j in 2..h - h / 10 {
            let branch = (j as f32 * 0.19 * (0.62 + 0.38 * (j % 6) as f32 / 5.)) as i32;
            for k in -branch..=branch {
                let v = y - h + j + k.abs() / 2;
                if rand(k * 107 + x + j * 51) > 0.105 || k.abs() < 2 {
                    self.pt(x + k, v, c)
                }
                if rand(j * 206 + k + x) > 0.68 {
                    self.pt(x + k, v + 1, c)
                }
            }
        }
    }
    fn cat(&mut self, x: i32, y: i32, t: f32, jump: f32, [fur, shade, accent]: [Ink; 3]) {
        let bounce = (jump * std::f32::consts::PI).sin();
        let y = y - (bounce * 8.).round() as i32;
        for i in 0..15 {
            let k = i as f32 / 14.;
            let a = (k * 4.8 - t * 2.4).sin();
            let dy = 2. + k * (3. + a * 2.5) + bounce * 4. * k;
            self.bar(
                x + 3 + i,
                y - dy.round() as i32,
                2,
                2,
                if i == 14 { fur } else { shade },
            );
        }
        let bob = (t * 2.2).sin().max(0.).round() as i32;
        for (j, row) in [
            ".#.......#..",
            ".##.....##..",
            ".#########..",
            "###########.",
            "###########.",
            "##########+.",
            "..#######++.",
            "..********..",
            "..######++..",
            "..######++..",
            "..######++..",
            ".#######+++.",
            ".######++++.",
            ".#####+++++.",
            "..++++++++..",
        ]
        .iter()
        .enumerate()
        {
            for (i, b) in row.bytes().enumerate() {
                let c = match b {
                    b'#' => fur,
                    b'+' => shade,
                    b'*' => accent,
                    _ => continue,
                };
                self.pt(
                    x + i as i32 - 6,
                    y - 15 + j as i32 - if j < 9 { bob } else { 0 },
                    c,
                )
            }
        }
        if bob == 1 {
            self.bar(x - 4, y - 7, 8, 1, fur);
        }
        for j in 0..8 {
            self.bar(
                x + 3 + j,
                y - 8 - bob + ((j as f32 * 0.6 - t * 4.).sin() * 1.1) as i32,
                1,
                2,
                accent,
            )
        }
    }
    fn present(&self, p: &mut Canvas, r: Rect) {
        let s = p.scale;
        let width = p.pixels.width() as usize;
        let height = p.pixels.height() as usize;
        let data = p.pixels.pixels_mut();
        let y0 = (r.y * s).round() as usize;
        let y1 = ((r.bottom() * s).round() as usize).min(height);
        // A world cell may span (say) 2.5 screen pixels. Only blend at
        // boundaries, by the portion of the screen pixel on either side.
        // This keeps the interior sharp and avoids alternating 2/3 px steps.
        let coverage = |i: usize, src: usize, dst: usize| {
            if src > dst {
                return (((2 * i + 1) * src / (2 * dst)), 0.);
            }
            let start = i * src;
            let index = start / dst;
            let excess = ((start % dst) + src).saturating_sub(dst);
            (index, excess as f32 / src as f32)
        };
        let w = self.w as usize;
        let columns: Vec<_> = (0..width).map(|i| coverage(i, w, width)).collect();
        let mut last = None;
        for y in y0..y1 {
            let (j, fy) = coverage(y - y0, H as usize, y1 - y0);
            let start = y * width;
            if last == Some((j, fy)) {
                data.copy_within(start - width..start, start);
                continue;
            }
            for (px, &(i, fx)) in data[start..start + width].iter_mut().zip(&columns) {
                let row = |k: usize| {
                    let idx = k * w + i;
                    let a = self.pixels[idx];
                    if fx == 0. {
                        a
                    } else {
                        mix(a, self.pixels[idx + 1], fx)
                    }
                };
                let mut c = row(j);
                if fy != 0. {
                    c = mix(c, row(j + 1), fy)
                }
                *px = Pixel::from_rgba((c >> 16) as u8, (c >> 8) as u8, c as u8, 255).unwrap()
            }
            last = Some((j, fy));
        }
    }
}
pub struct Lake {
    pub hour: f32,
    pub stars: f32,
    pub flies: f32,
    pub time: f32,
    pub comet: f32,
    pub accent: Ink,
    pub paper: Ink,
}
impl Lake {
    pub fn draw(&self, p: &mut Canvas, r: Rect) {
        let w = (r.w / r.h * H as f32).round().clamp(140., 2800.) as i32;
        self.world(w, 0).present(p, r)
    }
    fn world(&self, w: i32, scene: usize) -> World {
        let mut b = World {
            w,
            pixels: vec![0; (w * H) as usize],
        };
        let t = self.time;
        let u = self.hour.clamp(0., 2.);
        let day = (u - 1.).abs();
        let tone = |d, n, a| {
            if u < 1. {
                mix(d, n, u)
            } else {
                mix(n, a, u - 1.)
            }
        };
        let peak = tone(0x452a51, 0x15132e, 0x595691);
        let sky = tone(0xb55266, 0x504d9a, 0xe08e8f);
        let horizon = tone(0xff9e62, 0xaea5f9, 0xffdb9f);
        let light = tone(0xffe6a1, 0xfff9e3, 0xfff8d5);
        let near = tone(0x371f40, 0x22234d, 0x534065);
        let shade = tone(0x1e1328, 0x13142c, 0x332640);
        let ink = tone(0x100d18, 0x0b0b17, 0x191527);
        let mx = (w as f32 * (0.48 + (u - 1.) * 0.205)) as i32;
        let my = (36. + day * 14.).round() as i32;
        let rad = if w < 260 { 15 } else { 18 };
        for y in 0..H {
            let elev = y as f32 / 84.;
            let col = if elev < 0.6 {
                mix(peak, sky, elev.powf(1.7) * 2.38)
            } else {
                mix(sky, horizon, (elev - 0.60) * 2.5)
            };
            let col = mix(self.paper, col, (y as f32 / 24.).min(1.));
            for x in 0..w {
                let dx = x - mx;
                let dy = y - my;
                let ds = (dx * dx + dy * dy) as f32;
                let halo = (1. - ds.sqrt() / 56.).max(0.).powi(2) * 0.45;
                b.pt(
                    x,
                    y,
                    if halo > 0. {
                        mix(col, horizon, halo)
                    } else {
                        col
                    },
                );
            }
        }
        for i in 0..w {
            let x = (rand(i * 13 + 278) * w as f32) as i32;
            let y = 4 + (rand(i * 7 + 99) * 61.) as i32;
            let tw =
                (0.62 + 0.38 * (t * (1. + rand(i) * 2.) + i as f32 * 4.).sin()) * (1. - day * 0.8);
            let opacity = (self.stars * 1.6 - rand(35 + i * 5)).clamp(0., 1.) * tw;
            if opacity > 0.04 {
                let d = if i % 17 == 0 { (2.8 * tw) as i32 } else { 0 };
                b.star(x, y, d, mix(b.get(x, y), light, opacity));
            }
        }
        // A short streak and a smaller follower. Both pass behind the moon.
        for (start, offset) in [(0., 0), (0.27, 43)] {
            let q = (self.comet - start) / 0.88;
            if (0.0..1.).contains(&q) {
                let x = (w as f32 * 0.80 - q * (w as f32 * 0.45).min(168.)) as i32 - offset;
                let y = 7 + (46. * q) as i32;
                for i in 0..35 {
                    let a = (1. - i as f32 / 35.) * (q * std::f32::consts::PI).sin();
                    b.pt(x + i, y - i / 3, mix(b.get(x + i, y - i / 3), light, a));
                }
                b.star(x, y, (2. * (q * std::f32::consts::PI).sin()) as i32, light)
            }
        }
        for j in -rad..=rad {
            for i in -rad..=rad {
                if i * i + j * j > rad * rad + rad {
                    continue;
                }
                let craters = [
                    (-8, -5, 4),
                    (-4, -7, 4),
                    (-2, -3, 3),
                    (7, -9, 3),
                    (5, 5, 4),
                    (8, 7, 3),
                    (-7, 9, 2),
                    (-9, 6, 2),
                ];
                let spot = craters
                    .iter()
                    .any(|&(x, y, d)| (i - x) * (i - x) + (j - y) * (j - y) < d * d);
                let a = if spot {
                    0.17
                } else if (i - 3) * (i - 3) + (j + 3) * (j + 3) > rad * rad {
                    0.105
                } else {
                    0.
                };
                b.pt(mx + i, my + j, mix(light, sky, a * (1. - day)))
            }
        }
        // Long, stepped wisps of cloud.
        for i in 0..14 {
            let x = ((rand(i * 3 + 149) * ((w + 110) as f32) + t * (1. + rand(i + 281) * 1.5))
                % (w + 110) as f32) as i32
                - 55;
            let y = 35 + (rand(i * 23 + 4) * 39.) as i32;
            let c = mix(sky, horizon, 0.12 + rand(i) * 0.43);
            for j in -41..41 {
                let f = (1. - (j as f32 / 41.).abs()).powi(2);
                let h = ((noise(j as f32 * 0.11 + i as f32 * 17.) * 5. + 1.) * f + 0.25) as i32;
                if h > 0 {
                    b.bar(x + j, y - h, 1, h, c)
                }
            }
            b.bar(x - 9, y + 2, 18, 1, c);
        }
        // Three parallax silhouettes and the pine line along the far bank.
        if scene == 2 {
            // Alternating sunlit crests and leeward faces.
            for x in 0..w {
                let f = x as f32;
                for (i, c) in [0xe89879, 0xc86c55, 0x904557, 0x542c49, ink]
                    .into_iter()
                    .enumerate()
                {
                    let a = f * 0.036 + i as f32 * 2.7;
                    let y = (72. + i as f32 * 10. + a.sin() * 7. + (a * 1.6).cos() * 3.) as i32;
                    b.bar(x, y, 1, H - y, c);
                    if i < 4 && a.cos() > 0. {
                        b.bar(x, y, 1, 1 + (a.cos() * 3.) as i32, mix(c, horizon, 0.42))
                    }
                }
            }
            for (x, y, h) in [(65, 109, 23), (74, 111, 12), (180, 105, 19), (167, 111, 10)] {
                b.bar(x - 1, y - h, 3, h + 8, ink);
                b.pt(x, y - h - 1, ink);
                for (dir, k) in [(-1, 4), (1, 1)] {
                    let sy = y - h / 2 + k;
                    b.bar(x + (dir * 4).min(0), sy, 5, 2, ink);
                    b.bar(x + dir * 5 - 1, sy - 6, 3, 7, ink);
                }
            }
            // The streak startles a pair of swifts out of the dunes.
            if (0.0..1.15).contains(&self.comet) {
                for (i, offset) in [0, 13].into_iter().enumerate() {
                    let q = self.comet;
                    let x = (q * 260.) as i32 - offset;
                    let y = 64 - (q * 42.) as i32 + i as i32 * 5;
                    let tilt = (q * 22. + i as f32).sin().round() as i32;
                    b.pt(x, y, shade);
                    for sign in [-1, 1] {
                        b.pt(x + sign, y - tilt, shade);
                        b.pt(x + sign * 2, y - tilt, shade);
                        b.pt(x + sign * 3, y - tilt * 2, shade);
                    }
                }
            }
            return b;
        }
        for layer in 0..if scene == 1 { 1 } else { 3 } {
            let color = [mix(sky, near, 0.46), near, shade][layer as usize];
            for x in 0..w {
                let f = x as f32 / w as f32;
                let e = (f - 0.5).abs() * 2.;
                let v = x as f32 + layer as f32 * 177. + (u - 1.) * (layer + 1) as f32 * 3.;
                let detail = noise(v / 42.) * 18. + noise(v / 11.) * 5. + noise(v / 3.) * 2.;
                let y = (65. + layer as f32 * 7. - e * e * 32. + (1. - e) * 14.
                    - detail * (1. - layer as f32 * 0.19)) as i32;
                let y = y.min(83);
                b.bar(x, y, 1, 85 - y, color);
                if layer == 2 && rand(x + 654) > 0.42 {
                    let h = (rand(x) * e * 15.) as i32;
                    b.pine(x, y + 3, h + 3, color);
                    if h > 5 {
                        b.bar(x - 1, y - h / 2, 3, h / 2 + 1, color)
                    }
                }
            }
        }
        if scene == 1 {
            for layer in 0..2 {
                let mut x = layer - 4;
                while x < w {
                    let seed = x + layer * 111;
                    let width = 7 + (rand(seed) * 9.) as i32;
                    let height = 8 + (rand(seed + 65) * 33.) as i32;
                    let y = 85 - height;
                    let c = if layer == 0 { near } else { shade };
                    b.bar(x, y, width, height, c);
                    if height > 26 {
                        b.bar(x + 2, y - 3, width - 4, 3, c);
                        b.bar(x + 4, y - 10, 1, 8, c);
                        b.pt(x + 4, y - 11, light);
                    }
                    for row in (y + 2..84).step_by(4) {
                        for col in (x + 2..x + width - 1).step_by(3) {
                            let lit = rand(col * 331 + row);
                            let pulse = (1.
                                - (self.comet * 1.35 - col as f32 / w as f32 - 0.12).abs() * 6.)
                                .max(0.);
                            if lit > 0.56 - pulse * 0.35 {
                                b.bar(col, row, 1, 2, mix(c, light, lit * 0.85));
                            }
                        }
                    }
                    x += width + 1 + (rand(seed + 13) * 3.) as i32;
                }
            }
        }
        // Water samples the actual shoreline above it. Short broken reflections
        // shift independently at different distances from the viewer.
        for y in 85..H {
            let h = y - 85;
            let speed = t * (0.75 + rand(y) * 0.5);
            let depth = h as f32 / 42.;
            for x in 0..w {
                let f = x as f32;
                let q = noise((f - 8. * speed) / (4. + depth * 6.) + y as f32 * 353.);
                let offset = ((q - 0.5) * (8. + depth * 19.)) as i32;
                let mirror = b.get(x + offset, 83 - (h as f32 * 1.28) as i32);
                let mut c = mix(mirror, near, 0.33 + depth * 0.52);
                if q > 0.75 {
                    c = mix(c, horizon, 0.21)
                }
                let strip = (f - mx as f32 + (speed * 2. + y as f32 * 7.).sin() * 6.).abs();
                if strip < (5. + depth * 20.) * (0.6 + rand(y)) && q > 0.36 {
                    c = mix(c, light, (1. - depth * 0.66) * (q + 0.16))
                }
                b.pt(x, y, c)
            }
        }
        if scene == 1 {
            // The far shore lights follow the tower reflections.
            b.bar(0, 84, w, 1, ink);
            for x in (0..w).step_by(5) {
                b.pt(x, 84, horizon);
            }
            return b;
        }
        // Foreground headlands curve inward toward the lake.
        for x in 0..w {
            let f = x as f32 / w as f32;
            let edge = (f - 0.49).abs() * 2.;
            let y = (130. - edge.powi(3) * 51. - noise(x as f32 / 31.) * 5.) as i32;
            b.bar(x, y, 1, 128 - y, ink);
            if edge > 0.54 && x % 4 == 0 {
                let h = (edge.powi(5) * (14. + rand(x + 239) * 63.)) as i32;
                b.pine(x, y + 3, h, ink);
            }
            if edge > 0.25 && rand(x * 3 + 533) > 0.36 {
                let h = (rand(x + 398) * 6.) as i32;
                b.bar(x, y - h, 1, h, ink);
                if rand(x) > 0.84 {
                    b.pt(x, y - h, mix(ink, self.accent, 0.6))
                }
            }
        }
        let dock = (w as f32 * 0.61) as i32;
        let dock_end = (w as f32 * 0.89) as i32;
        for x in (dock + 2..dock_end).step_by(17) {
            b.bar(x, 106, 3, 22, ink)
        }
        b.bar(dock - 2, 105, dock_end - dock + 2, 3, ink);
        for x in (dock - 2..dock_end).step_by(6) {
            b.bar(x, 105, 5, 1, near)
        }
        b.cat(
            dock + 11,
            105,
            t,
            ((self.comet - 0.16) * 2.).clamp(0., 1.),
            [
                light,
                mix(horizon, light, 0.54),
                tone(0xf87255, 0x9681f5, 0xe4595a),
            ],
        );
        for i in 0..32 {
            let a = t * (0.9 + rand(i + 48)) + i as f32 * 19.;
            let x = (rand(498 + i * 3) * w as f32 + 6. * a.cos()) as i32;
            let y = (82. + rand(622 + i * 17) * 41. + 3. * (a * 1.3).sin()) as i32;
            let glow = (0.5 + 0.5 * (a * 2.).sin()) * self.flies;
            if glow > 0.07 {
                b.star(x, y, 1, mix(b.get(x, y), 0xffde81, glow * 0.28));
                b.pt(x, y, mix(b.get(x, y), 0xffee99, glow));
            }
        }
        for y in 108..H {
            for x in 0..w {
                let v = ((y - 108) as f32 / 19.).powi(2);
                b.pt(x, y, mix(b.get(x, y), self.paper, v))
            }
        }
        b
    }
}

// Composite the worlds before scaling. This keeps overlapping pixels aligned
// during fast scene changes, including when a transition is interrupted.
pub(super) fn landscape(p: &mut Canvas, face: Rect, weights: [f32; 3], mut lake: Lake) {
    let w = 248;
    let mut worlds = weights
        .into_iter()
        .enumerate()
        .filter(|(_, weight)| *weight > 0.001)
        .map(|(i, weight)| {
            lake.hour = [1., 0., 2.][i];
            (lake.world(w, i), weight)
        });
    let Some((mut b, mut total)) = worlds.next() else {
        return;
    };
    // Adjacent scenes share a soft, curved boundary. A third selection
    // mid-sweep can keep both edges moving without restarting either one.
    for (next, weight) in worlds {
        let boundary = total;
        total += weight;
        for (index, (dst, src)) in b.pixels.iter_mut().zip(next.pixels).enumerate() {
            let col = (index as i32 % w) as f32 / w as f32;
            let row = (index as i32 / w) as f32 / H as f32;
            let x = 0.18 + col * 0.68 - 0.09 * row * (1. - row) * 4.;
            let u = ((x - boundary) * 6. + 0.5).clamp(0., 1.);
            *dst = mix(*dst, src, u * u * (3. - 2. * u))
        }
    }
    let d = (face.w * p.scale).round().max(2.) as u32;
    let h = (d as f32 * H as f32 / w as f32).round() as u32;
    let mut tile = tiny_skia::Pixmap::new(d, h).unwrap();
    b.present(
        &mut Canvas {
            pixels: &mut tile,
            scale: 1.,
            fonts: p.fonts,
        },
        forma_engine::rect(0., 0., d as f32, h as f32),
    );
    let r = d as f32 / 2.;
    let ox = (face.x * p.scale).round() as i32;
    let oy = (face.bottom() * p.scale).round() as i32 - h as i32;
    let stride = p.pixels.width() as usize;
    let data = p.pixels.data_mut();
    for y in 0..h as i32 {
        let dy = y as f32 + 0.5 + r - h as f32;
        let edge = (r * r - dy * dy).max(0.).sqrt();
        let fade = (y as f32 / h as f32 * 4.).min(1.);
        for x in (r - edge).floor() as i32..(r + edge).ceil() as i32 {
            let dx = x as f32 + 0.5 - r;
            let a = (r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0., 1.) * fade;
            let src = (y as usize * d as usize + x as usize) * 4;
            let dst = ((oy + y) as usize * stride + (ox + x) as usize) * 4;
            for k in 0..3 {
                let v = data[dst + k] as f32;
                data[dst + k] = (v + (tile.data()[src + k] as f32 - v) * a).round() as u8;
            }
        }
    }
}

pub(crate) mod cabin;

pub(crate) mod city;
impl World {
    fn panel(&self, p: &mut Canvas, r: Rect) {
        self.panel_radius(p, r, 24.)
    }
    fn panel_radius(&self, p: &mut Canvas, r: Rect, radius: f32) {
        let tile = self.scaled_panel(p, r);
        Self::blit_panel(p, r, radius, &tile)
    }
    fn scaled_panel(&self, p: &Canvas, r: Rect) -> tiny_skia::Pixmap {
        // Present at the actual device scale. The backdrop stays available beneath the tray.
        let width = (r.w * p.scale).round().max(1.) as u32;
        let height = (r.h * p.scale).round().max(1.) as u32;
        let mut tile = tiny_skia::Pixmap::new(width, height).unwrap();
        self.present(
            &mut Canvas {
                pixels: &mut tile,
                scale: 1.,
                fonts: p.fonts,
            },
            forma_engine::rect(0., 0., width as f32, height as f32),
        );
        tile
    }
    fn blit_panel(p: &mut Canvas, r: Rect, radius: f32, tile: &tiny_skia::Pixmap) {
        let (width, height) = (tile.width(), tile.height());
        let stride = p.pixels.width() as usize;
        let x = (r.x * p.scale).round() as usize;
        let y = (r.y * p.scale).round() as usize;
        let radius = (radius * p.scale).min(width.min(height) as f32 * 0.5);
        let row = width as usize;
        let dst = p.pixels.pixels_mut();
        for j in 0..height as usize {
            let dy = (radius - (j.min(height as usize - 1 - j) as f32 + 0.5)).max(0.);
            let inset = (radius - (radius * radius - dy * dy).max(0.).sqrt()).round() as usize;
            let start = (y + j) * stride + x;
            dst[start + inset..start + row - inset]
                .copy_from_slice(&tile.pixels()[j * row + inset..j * row + row - inset]);
        }
    }
}
pub(crate) mod coast;
pub(crate) mod signal;
pub(crate) mod train;
