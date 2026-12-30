//! Shared Rust motion studies. Render a side-by-side RGBA stream with --film.
#[path = "atelier/couture.rs"]
mod couture;
#[path = "atelier/cut.rs"]
mod cut;
#[path = "atelier/lacquer.rs"]
mod lacquer;
#[allow(dead_code)]
#[path = "../src/moonrise/serif.rs"]
mod typography;
#[allow(unused_imports)]
use forma_engine::{mix, rect, rgb, Canvas, FontStyle::*, Fonts, Glyph, Ink, Rect, Surface};
#[allow(unused_imports)]
use std::f32::consts::{PI, TAU};
use typography::title as serif;
fn path(p: &mut Canvas, b: tiny_skia::PathBuilder, ink: Ink) {
    if let Some(shape) = b.finish() {
        let mut brush = tiny_skia::Paint::default();
        brush.set_color(rgb(ink));
        p.pixels.fill_path(
            &shape,
            &brush,
            tiny_skia::FillRule::Winding,
            tiny_skia::Transform::from_scale(p.scale, p.scale),
            None,
        );
    }
}
struct State {
    accent: Ink,
    reduced: bool,
    mode: f32,
    chosen: usize,
    amount: f32,
    on: f32,
    saved: f32,
    pulse: [f32; 4],
    press: [f32; 4],
}
struct Study {
    state: State,
    mirror: bool,
    confirmed: bool,
    held: Option<usize>,
}
impl Study {
    fn new() -> Self {
        Self {
            state: State {
                accent: 0xff1744,
                reduced: false,
                mode: 1.,
                chosen: 1,
                amount: 0.62,
                on: 0.,
                saved: 0.,
                pulse: [0.; 4],
                press: [0.; 4],
            },
            mirror: false,
            confirmed: false,
            held: None,
        }
    }
    fn event(&mut self, phase: u32, row: usize, value: f32) {
        let s = &mut self.state;
        if phase == 1 {
            self.held = Some(row);
        }
        if self.held == Some(1) && phase != 3 {
            s.amount = value.clamp(0., 1.);
            self.confirmed = false;
        }
        if phase == 2 && self.held == Some(row) {
            if !s.reduced {
                s.pulse[row] = 1.;
            }
            if row != 3 {
                self.confirmed = false;
            }
            match row {
                0 => s.chosen = (value as usize).min(2),
                2 => {
                    self.mirror = if value < 0. {
                        !self.mirror
                    } else {
                        value >= 0.5
                    }
                }
                3 => self.confirmed = true,
                _ => {}
            }
        }
        if phase >= 2 {
            self.held = None;
        }
    }
    fn advance(&mut self, dt: f32) {
        let s = &mut self.state;
        let approach = |v: &mut f32, target: f32, rate: f32| {
            *v = target + (*v - target) * (-dt * rate).exp();
            if s.reduced || (*v - target).abs() < 0.001 {
                *v = target;
            }
        };
        approach(&mut s.mode, s.chosen as f32, 18.);
        approach(&mut s.on, u8::from(self.mirror) as f32, 15.);
        approach(&mut s.saved, u8::from(self.confirmed) as f32, 12.);
        for i in 0..4 {
            s.pulse[i] = if s.reduced {
                0.
            } else {
                (s.pulse[i] - dt / 0.6).max(0.)
            };
            approach(&mut s.press[i], u8::from(self.held == Some(i)) as f32, 32.);
        }
    }
    fn draw(&self, fonts: &Fonts, px: &mut Surface, column: usize) {
        px.fill(rgb(0x080708));
        let scale = px.width() as f32 / 400.;
        let mut p = Canvas {
            pixels: px,
            fonts,
            scale,
        };
        [couture::draw, lacquer::draw, cut::draw][column](&mut p, &self.state);
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use std::io::Write;
    let film = std::env::args().any(|a| a == "--film");
    let mut study = Study::new();
    let fonts = Fonts::default();
    let mut out = std::io::stdout().lock();
    let mut frame = Surface::new(2400, 1160).unwrap();
    let mut px = Surface::new(800, 1160).unwrap();
    let mut pointer = (360., 560.);
    // frame, row, pointer position on press, value
    let actions = [
        (48, 0, 313., 2.),
        (123, 0, 83., 0.),
        (200, 1, 238., 0.62),
        (382, 2, 330., 1.),
        (451, 2, 284., 0.),
        (509, 2, 330., 1.),
        (590, 3, 259., 1.),
        (720, 0, 200., 1.),
    ];
    for n in 0..822 {
        if n == 810 {
            study.state.accent = 0xb69aff;
            study.state.reduced = true;
            study.event(1, 0, 2.);
            study.event(2, 0, 2.);
        }
        for &(at, row, x, v) in &actions {
            let y = [102., 257., 354., 489.][row];
            if (at - 30..=at).contains(&n) {
                let w = 2. / (at - n + 2) as f32;
                pointer.0 += (x - pointer.0) * w;
                pointer.1 += (y - pointer.1) * w;
            }
            if n == at {
                study.event(1, row, v);
            }
            if row == 1 && (at..at + 135).contains(&n) {
                let f = (n - at) as f32 / 45.;
                let i = f as usize;
                let values = [0.62, 0.93, 0.17, 0.78];
                let value = values[i]
                    + (values[i + 1] - values[i]) * (0.5 - 0.5 * ((f - i as f32) * PI).cos());
                pointer.0 = 42. + 316. * value;
                study.event(0, row, value);
            }
            if n == at + if row == 1 { 135 } else { 10 } {
                study.event(2, row, if row == 1 { 0.78 } else { v });
            }
        }
        study.advance(1. / 60.);
        if film && n >= 810 {
            break;
        }
        if !film && ![0, 62, 95, 215, 390, 420, 605, 685, 812].contains(&n) {
            continue;
        }
        for i in 0..3 {
            study.draw(&fonts, &mut px, i);
            if film && (22..777).contains(&n) {
                let mut p = Canvas {
                    pixels: &mut px,
                    scale: 2.,
                    fonts: &fonts,
                };
                let (x, y) = pointer;
                p.dot(x, y, 5.6, 0x151114);
                p.dot(x, y, 4.4, 0xfffcf4);
                if study.held.is_some() {
                    p.dot(x, y, 2.8, study.state.accent);
                }
            }
            frame.draw_pixmap(
                i as i32 * 800,
                0,
                px.as_ref(),
                &tiny_skia::PixmapPaint::default(),
                tiny_skia::Transform::identity(),
                None,
            );
        }
        if film {
            out.write_all(frame.data()).unwrap();
        } else {
            frame.save_png(format!("frame-{n}.png")).unwrap();
        }
    }
}
#[cfg(target_arch = "wasm32")]
fn main() {}
#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    thread_local! {static SCENE: std::cell::RefCell<(Study,Fonts,Surface)>=std::cell::RefCell::new((Study::new(),Fonts::default(),Surface::new(600,870).unwrap()));}
    #[no_mangle]
    pub extern "C" fn input(phase: u32, row: usize, value: f32) {
        SCENE.with_borrow_mut(|(s, _, _)| {
            if phase == 4 {
                *s = Study::new()
            } else if row < 4 {
                s.event(phase, row, value)
            }
        });
    }
    #[no_mangle]
    pub extern "C" fn render(i: usize, time: f32, ink: Ink, reduced: u32) -> *const u8 {
        SCENE.with_borrow_mut(|(s, fonts, px)| {
            if i == 0 {
                s.state.accent = ink;
                s.state.reduced = reduced != 0;
                s.advance(time);
            }
            s.draw(fonts, px, i);
            px.data().as_ptr()
        })
    }
}
