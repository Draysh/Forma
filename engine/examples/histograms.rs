//! Three synchronized histogram designs. Run with --film for 1920x660 RGBA at 60 fps.
use forma_engine::{
    rect, rgb, Action, Canvas, Controls, FontStyle::*, Fonts, HistogramStyle::*, ScaleTrack,
    Surface, Theme,
};
const LEVELS: [f32; 16] = [
    0.24, 0.42, 0.38, 0.54, 0.67, 0.45, 0.32, 0.45, 0.64, 0.54, 0.49, 0.65, 0.84, 0.72, 0.69, 0.88,
];
struct Study {
    fonts: Fonts,
    image: Surface,
    ui: [Controls; 3],
    bin: usize,
}
impl Study {
    fn new() -> Self {
        Self {
            fonts: Fonts::default(),
            image: Surface::new(1920, 660).unwrap(),
            ui: [Column, Silk, Pearls].map(|style| {
                let mut u = Controls::default();
                u.set_couture(true);
                u.histogram_style = style;
                u
            }),
            bin: 9,
        }
    }
    fn paint(&mut self, dt: f32, phase: u8, x: f32, accent: u32, reduced: bool) -> bool {
        let mut t = Theme::new(false, accent);
        t.paper = 0x080708;
        t.ink = 0xfff6e8;
        t.secondary = 0xb9b1ae;
        self.image.fill(rgb(t.paper));
        let mut p = Canvas {
            pixels: &mut self.image,
            fonts: &self.fonts,
            scale: 2.,
        };
        let mut moving = false;
        for (i, u) in self.ui.iter_mut().enumerate() {
            let left = i as f32 * 320. + 24.;
            let px = left + 13. + 246. * x;
            let act = if phase == 3 {
                u.step(1, x as i32)
            } else {
                u.pointer(phase, px, 174.)
            };
            if let Some(Action::Set(_, value)) = act {
                self.bin = value.round() as usize;
            }
            u.theme = t;
            u.reduced = reduced;
            u.begin(dt);
            let name = ["Column", "Silk", "Pearls"][i];
            p.text(&format!("0{}", i + 1), left, 48., 14., Label, t.accent);
            p.text(name, left + 29., 48., 20., Label, t.ink);
            let val = format!("{}%", (LEVELS[self.bin] * 100.).round());
            let w = p.couture_width(&val, 24.);
            p.couture_text(rect(left + 272. - w, 36., w, 24.), &val, t.ink);
            u.scale_slider(
                &mut p,
                1,
                rect(left, 92., 272., 151.),
                "Bin",
                ScaleTrack::Histogram(&LEVELS),
                self.bin,
            );
            u.finish_with_focus(&mut p, false);
            p.text(
                &format!("Bin {:02}   /   16", self.bin + 1),
                left,
                278.,
                14.,
                Body,
                t.secondary,
            );
            moving |= u.moving;
        }
        moving
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use std::io::Write;
    let mut study = Study::new();
    let mut out = std::io::stdout().lock();
    study.paint(1., 0, -1., 0xff1744, false);
    if !std::env::args().any(|a| a == "--film") {
        study.image.save_png("Studies.png").unwrap();
        study.paint(1., 0, -1., 0xb997ff, true);
        study.image.save_png("Iris.png").unwrap();
        return;
    }
    let mut prev = 0.6;
    for (phase, target, count) in [
        (0, -1., 55),
        (0, 0.6, 14),
        (1, 0.6, 14),
        (0, 0.93, 62),
        (0, 0.13, 94),
        (2, 0.13, 15),
        (0, -1., 48),
        (1, 0.73, 15),
        (2, 0.73, 10),
        (0, -1., 52),
        (1, 0.73, 12),
        (0, 0., 65),
        (0, 1., 92),
        (0, 0.60, 55),
        (2, 0.60, 16),
        (0, -1., 70),
    ] {
        for j in 1..=count {
            let u = j as f32 / count as f32;
            let x = if prev < 0. || target < 0. {
                target
            } else {
                prev + (target - prev) * u * u * (3. - 2. * u)
            };
            study.paint(1. / 60., if j == 1 { phase } else { 0 }, x, 0xff1744, false);
            out.write_all(study.image.data()).unwrap();
        }
        prev = target;
    }
}
#[cfg(target_arch = "wasm32")]
fn main() {}
#[cfg(target_arch = "wasm32")]
mod browser {
    use super::*;
    thread_local! {static STUDY:std::cell::RefCell<Study>=std::cell::RefCell::new(Study::new());}
    #[no_mangle]
    pub extern "C" fn frame(dt: f32, phase: u8, x: f32, accent: u32, reduced: bool) -> *const u8 {
        STUDY.with(|s| {
            let mut s = s.borrow_mut();
            s.paint(dt, phase, x, accent, reduced);
            s.image.data().as_ptr()
        })
    }
    #[no_mangle]
    pub extern "C" fn bin() -> usize {
        STUDY.with(|s| s.borrow().bin)
    }
}
