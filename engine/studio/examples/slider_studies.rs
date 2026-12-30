//! Three glass-free Moonrise studies. A single input drives all three columns.
//! Run record-slider-studies.sh for the offline comparison and 60 fps film.
use forma_engine::{
    mix, rect, rgb, Action, Canvas, Controls, FontStyle, Fonts, Ink, Motion, Rect, Role, Spring,
    Surface, Theme,
};
use tiny_skia::{FillRule, Paint, PathBuilder, Transform};
#[path = "slider_studies/notch.rs"]
mod notch;
#[path = "slider_studies/quill.rs"]
mod quill;
#[path = "slider_studies/ribbon.rs"]
mod ribbon;
#[path = "../src/moonrise/serif.rs"]
mod serif;

const PAPER: Ink = 0x060607;
const INK: Ink = 0xfffaf3;
const RAIL: Ink = 0x505054;
const BAR: Ink = 0x79777a;
const ACCENT: Ink = 0xff1744;
const DATA: [f32; 16] = [
    0.24, 0.42, 0.38, 0.54, 0.67, 0.45, 0.32, 0.45, 0.64, 0.54, 0.49, 0.65, 0.84, 0.72, 0.69, 0.88,
];
const NAMES: [&str; 3] = ["Quill", "Ribbon", "Notch"];
const MAX: [f32; 2] = [100., 15.];
const WIDTH: f32 = 1280.;
const HEIGHT: f32 = 552.;

fn fill(p: &mut Canvas, mut b: PathBuilder, color: Ink) {
    b.close();
    if let Some(path) = b.finish() {
        let mut paint = Paint::default();
        paint.set_color(rgb(color));
        p.pixels.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::from_scale(p.scale, p.scale),
            None,
        );
    }
}

#[derive(Clone, Copy)]
struct Pose {
    x: f32,
    y: f32,
    w: f32,
    f: f32,
    press: f32,
    velocity: f32,
    follow: f32,
    bin: usize,
    pulse: f32,
}

struct Row {
    value: f32,
    press: Motion,
    follow: Motion,
    age: f32,
}
impl Row {
    fn new(index: usize, value: f32) -> Self {
        Self {
            value,
            press: Motion::default(),
            follow: Motion::at(value / MAX[index]),
            age: 1.,
        }
    }
    fn change(&mut self, value: f32) {
        if value != self.value {
            self.value = value;
            self.age = 0.;
        }
    }
}

struct Study {
    ui: Controls,
    fonts: Fonts,
    rows: [Row; 2],
    image: Surface,
    scale: f32,
    stacked: bool,
}

impl Study {
    fn new(scale: f32, stacked: bool) -> Self {
        let mut ui = Controls::default();
        ui.set_moonrise(true);
        ui.theme = Theme::new(false, ACCENT);
        let (w, h) = if stacked {
            (400., 1260.)
        } else {
            (WIDTH, HEIGHT)
        };
        let mut s = Self {
            ui,
            fonts: Fonts::default(),
            rows: [Row::new(0, 64.), Row::new(1, 9.)],
            image: Surface::new((w * scale).round() as u32, (h * scale).round() as u32).unwrap(),
            scale,
            stacked,
        };
        s.draw(0.);
        s
    }
    fn pointer(&mut self, phase: u8, x: f32, y: f32) {
        if let Some(Action::Set(id, v)) = self.ui.pointer(phase, x, y) {
            self.rows[(id % 2) as usize].change(v);
        }
    }
    fn draw(&mut self, dt: f32) -> bool {
        self.ui.begin(dt);
        let mut moving = false;
        let reduced = self.ui.reduced;
        for (i, r) in self.rows.iter_mut().enumerate() {
            let held = (0..3).any(|col| self.ui.dragging(2 * col + i as u32));
            moving |= r
                .press
                .advance(held as u8 as f32, Spring::new(560., 35.), dt, reduced);
            moving |= r
                .follow
                .advance(r.value / MAX[i], Spring::new(620., 40.), dt, reduced);
            r.age += dt;
            moving |= !reduced && i == 1 && r.age < 0.19;
        }
        let p = &mut Canvas {
            pixels: &mut self.image,
            fonts: &self.fonts,
            scale: self.scale,
        };
        p.pixels.fill(rgb(PAPER));
        for (col, name) in NAMES.iter().enumerate() {
            let x = if self.stacked {
                32.
            } else {
                68. + 404. * col as f32
            };
            let top = if self.stacked { 420. * col as f32 } else { 0. };
            let w = 336.;
            // Fit the Q by cap height, letting its descender hang below the baseline.
            let mut head = if self.stacked {
                rect(x - 5., top + 30., w + 10., 60.)
            } else {
                rect(x - 5., 61., w + 10., 78.)
            };
            if col == 0 {
                head.h *= 1.32;
            }
            serif::chapter(p, head, name, self.ui.theme, 1.);
            for (i, r) in self.rows.iter().enumerate() {
                let id = (2 * col + i) as u32;
                let (label, y) = if self.stacked {
                    [(148., 199.), (269., 362.)][i]
                } else {
                    [(223., 283.), (370., 479.)][i]
                };
                let (label, y) = (top + label, top + y);
                let hit = if i == 0 {
                    rect(x - 13., y - 28., w + 26., 56.)
                } else {
                    rect(x - 13., y - 72., w + 26., 94.)
                };
                let title = ["Slider", "Histogram"][i];
                self.ui.register(
                    id,
                    hit,
                    title,
                    Role::Slider {
                        min: 0.,
                        max: MAX[i],
                        value: r.value,
                    },
                );
                let f = r.value / MAX[i];
                let press = r.press.value.clamp(0., 1.);
                let bin = self.rows[1].value as usize;
                let pulse = if reduced {
                    0.
                } else {
                    (std::f32::consts::PI * (r.age / 0.18).min(1.))
                        .sin()
                        .max(0.)
                };
                let s = Pose {
                    x,
                    y,
                    w,
                    f,
                    bin,
                    press,
                    pulse,
                    follow: r.follow.value.clamp(0., 1.),
                    velocity: (r.follow.velocity * 0.52).clamp(-1., 1.),
                };
                p.text(title, x - 4., label, 22., FontStyle::Label, INK);
                let pct = if i == 0 { r.value } else { DATA[bin] * 100. };
                let value = format!("{pct:.0}%");
                let size = 19.;
                let left = x + w + 4. - p.width(&value, size, FontStyle::Body);
                let color = mix(0xd0cdca, INK, press);
                p.text(&value, left, label, size, FontStyle::Body, color);
                if i == 1 {
                    let tag = format!("Bin {}", bin + 1);
                    p.text(
                        &tag,
                        x + w - 53. - p.width(&tag, 17., FontStyle::Body),
                        label,
                        17.,
                        FontStyle::Body,
                        0xa4a1a0,
                    );
                }
                match (col, i) {
                    (0, 0) => quill::slider(p, s),
                    (0, _) => quill::histogram(p, s),
                    (1, 0) => ribbon::slider(p, s),
                    (1, _) => ribbon::histogram(p, s),
                    (_, 0) => notch::slider(p, s),
                    _ => notch::histogram(p, s),
                }
            }
        }
        moving
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::io::Result<()> {
    use std::io::{self, Write};
    let mut scene = Study::new(1.5, false);
    if !std::env::args().any(|a| a == "--film") {
        scene.image.save_png("Directions.png").unwrap();
        Study::new(2., true).image.save_png("Phone.png").unwrap();
        return Ok(());
    }
    let mut out = io::stdout().lock();
    // Row, frames, phase on entry and destination. Each path is evaluated in
    // physical control coordinates and quantized by Forma, just like live input.
    let mut pos = [0.64, 0.6];
    for (row, n, phase, to) in [
        (0, 64, 0, 0.64),
        (0, 21, 1, 0.64),
        (0, 71, 0, 0.16),
        (0, 96, 0, 0.91),
        (0, 41, 0, 0.58),
        (0, 49, 2, 0.58),
        (1, 19, 1, 0.60),
        (1, 72, 0, 0.13),
        (1, 110, 0, 1.0),
        (1, 58, 0, 0.40),
        (1, 47, 2, 0.40),
        (0, 14, 1, 0.58),
        (0, 48, 0, 0.),
        (0, 50, 0, 1.),
        (0, 41, 0, 0.64),
        (0, 31, 2, 0.64),
        (1, 14, 1, 0.40),
        (1, 48, 0, 0.),
        (1, 65, 0, 0.8),
        (1, 32, 0, 0.6),
        (1, 78, 2, 0.6),
    ] {
        let hit = scene.ui.hit(row).unwrap().rect;
        let y = if row == 0 {
            hit.cy()
        } else {
            hit.bottom() - 34.
        };
        let from = pos[row as usize];
        for frame in 1..=n {
            let t = frame as f32 / n as f32;
            let f = from + (to - from) * t * t * (3. - 2. * t);
            scene.pointer(
                if frame == 1 { phase } else { 0 },
                hit.x + 13. + (hit.w - 26.) * f,
                y,
            );
            scene.draw(1. / 60.);
            out.write_all(scene.image.data())?;
        }
        pos[row as usize] = to;
    }
    Ok(())
}
#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use std::cell::RefCell;
    thread_local! { static BOARD:RefCell<Option<Study>>=const{RefCell::new(None)}; }
    fn with<T>(f: impl FnOnce(&mut Study) -> T) -> T {
        BOARD.with(|s| f(s.borrow_mut().as_mut().unwrap()))
    }
    #[no_mangle]
    pub extern "C" fn layout(stacked: bool, scale: f32) {
        BOARD.with(|b| {
            let mut current = b.borrow_mut();
            let mut s = Study::new(scale.clamp(1., 3.), stacked);
            if let Some(old) = current.take() {
                s.rows = old.rows;
                s.draw(6.);
            }
            *current = Some(s);
        })
    }
    #[no_mangle]
    pub extern "C" fn measure(which: u32) -> f32 {
        with(|s| match which {
            0 => s.image.width() as f32,
            1 => s.image.height() as f32,
            2 => s.rows[0].value,
            3 => s.rows[1].value,
            4 => DATA[s.rows[1].value as usize] * 100.,
            _ => {
                let r = s.ui.hit((which - 5) / 4).unwrap().rect;
                [r.x, r.y, r.w, r.h][((which - 5) % 4) as usize]
            }
        })
    }
    #[no_mangle]
    pub extern "C" fn pointer(phase: u8, x: f32, y: f32) {
        with(|s| s.pointer(phase, x, y))
    }
    #[no_mangle]
    pub extern "C" fn change(id: usize, value: f32) {
        with(|s| s.rows[id % 2].change(value.round().clamp(0., MAX[id % 2])));
    }
    #[no_mangle]
    pub extern "C" fn frame(dt: f32, reduced: bool) -> bool {
        with(|s| {
            s.ui.reduced = reduced;
            s.draw(dt)
        })
    }
    #[no_mangle]
    pub extern "C" fn pixels() -> *const u8 {
        with(|s| s.image.data().as_ptr())
    }
}
