//! A working preset editor. The native tour and browser use identical controls.
use forma_engine::{rect, rgb, Action, Canvas, Controls, FontStyle::Label, Fonts, Surface, Theme};
struct Editor {
    ui: Controls,
    fonts: Fonts,
    pixels: Surface,
    mode: usize,
    intensity: f32,
    mirror: bool,
    saved: bool,
    request: bool,
    keyboard: bool,
}
impl Editor {
    fn new() -> Self {
        let mut ui = Controls::default();
        ui.set_moonrise(true);
        let mut e = Self {
            ui,
            fonts: Fonts::default(),
            pixels: Surface::new(800, 1160).unwrap(),
            mode: 1,
            intensity: 62.,
            mirror: false,
            saved: false,
            request: false,
            keyboard: false,
        };
        e.paint(1., 0xff1744, false, false);
        e
    }
    fn act(&mut self, action: Option<Action>) {
        match action {
            Some(Action::Activate(id @ 1..=3)) => self.mode = id as usize - 1,
            Some(Action::Set(4, x)) => self.intensity = x.round().clamp(0., 100.),
            Some(Action::Activate(5)) => self.mirror = !self.mirror,
            Some(Action::Activate(6)) => {
                self.request = true;
                return;
            }
            _ => return,
        }
        self.saved = false;
    }
    fn pointer(&mut self, phase: u8, x: f32, y: f32) {
        self.keyboard = false;
        let action = self.ui.pointer(phase, x, y);
        self.act(action)
    }
    fn paint(&mut self, dt: f32, accent: u32, reduced: bool, light: bool) {
        let ui = &mut self.ui;
        let mut t = Theme::new(light, accent);
        if !light {
            t.paper = 0x080708;
            t.ink = 0xfff6e8;
            t.secondary = 0xb9b1ae;
        }
        ui.theme = t;
        ui.reduced = reduced;
        let mut p = Canvas {
            pixels: &mut self.pixels,
            scale: 2.,
            fonts: &self.fonts,
        };
        p.pixels.fill(rgb(t.paper));
        ui.begin(dt);
        for (text, y) in [("MOTION", 48.), ("INTENSITY", 207.), ("MIRROR", 352.)] {
            let mut x = 28.;
            for c in text.chars() {
                x = p.text(&c.to_string(), x, y, 13., Label, t.ink) + 2.35;
            }
        }
        ui.couture_modes(
            &mut p,
            1,
            rect(28., 72., 344., 76.),
            &["Soft", "Snap", "Bounce"],
            self.mode,
        );
        ui.couture_intensity(
            &mut p,
            4,
            rect(28., 180., 344., 100.),
            "Intensity",
            self.intensity,
        );
        ui.couture_switch(&mut p, 5, rect(286., 324., 86., 56.), "Mirror", self.mirror);
        ui.couture_save(
            &mut p,
            6,
            rect(28., 442., 344., 92.),
            "Save preset",
            "Saved",
            self.saved,
        );
        ui.finish_with_focus(&mut p, self.keyboard);
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use std::io::Write;
    let film = std::env::args().any(|a| a == "--film");
    let mut s = Editor::new();
    let mut out = std::io::stdout().lock();
    let mut pos = (360., 560.);
    for n in 0..810 {
        for (at, row, x, y) in [
            (48, 0, 313., 102.),
            (123, 0, 83., 102.),
            (200, 1, 238., 257.),
            (382, 2, 330., 354.),
            (451, 2, 343., 354.),
            (509, 2, 313., 354.),
            (590, 3, 259., 489.),
            (720, 0, 200., 102.),
        ] {
            if (at - 30..=at).contains(&n) {
                let w = 2. / (at - n + 2) as f32;
                pos.0 += (x - pos.0) * w;
                pos.1 += (y - pos.1) * w;
                s.pointer(0, pos.0, pos.1);
            }
            if n == at {
                s.pointer(1, x, y);
            }
            if row == 1 && (at..at + 135).contains(&n) {
                let f = (n - at) as f32 / 45.;
                let i = f as usize;
                let values = [0.62, 0.93, 0.17, 0.78];
                let value = values[i]
                    + (values[i + 1] - values[i])
                        * (0.5 - 0.5 * ((f - i as f32) * std::f32::consts::PI).cos());
                pos.0 = 42. + 316. * value;
                s.pointer(0, pos.0, pos.1);
            }
            if n == at + if row == 1 { 135 } else { 10 } {
                s.pointer(2, pos.0, pos.1);
            }
        }
        if s.request {
            s.saved = true;
            s.request = false;
        }
        s.paint(1. / 60., 0xff1744, false, false);
        if n == 680 {
            assert!(s.saved && s.mirror && s.mode == 0);
            assert!((s.intensity - 78.).abs() <= 1.);
        }
        if film {
            if (22..777).contains(&n) && !matches!(n,392..=420|461..=478|519..=559) {
                let mut p = Canvas {
                    pixels: &mut s.pixels,
                    scale: 2.,
                    fonts: &s.fonts,
                };
                p.dot(pos.0, pos.1, 5.6, 0x151114);
                p.dot(pos.0, pos.1, 4.4, 0xfffcf4);
            }
            out.write_all(s.pixels.data()).unwrap();
        } else if [0, 95, 325, 387, 430, 611, 680].contains(&n) {
            s.pixels.save_png(format!("frame-{n}.png")).unwrap();
        }
    }
    if !film {
        for (light, name) in [(true, "paper"), (false, "iris")] {
            s.paint(1., if light { 0x7136a0 } else { 0xb59aff }, true, light);
            s.pixels.save_png(format!("{name}.png")).unwrap();
        }
    }
}
#[cfg(target_arch = "wasm32")]
fn main() {}
#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    thread_local! {static EDITOR:std::cell::RefCell<Editor>=std::cell::RefCell::new(Editor::new());}
    #[no_mangle]
    pub extern "C" fn render(dt: f32, accent: u32, reduced: u32, light: u32) -> *const u8 {
        EDITOR.with_borrow_mut(|s| {
            s.paint(dt, accent, reduced != 0, light != 0);
            s.pixels.data().as_ptr()
        })
    }
    #[no_mangle]
    pub extern "C" fn input(phase: u8, x: f32, y: f32) -> u32 {
        EDITOR.with_borrow_mut(|s| {
            let id = x as u32;
            match phase {
                0..=3 => s.pointer(phase, x, y),
                4 => {
                    s.keyboard = true;
                    s.ui.focus = (id > 0).then_some(id);
                }
                5 | 6 => {
                    let a = s.ui.key(id, phase == 5);
                    s.act(a)
                }
                7 => s.act(Some(Action::Set(4, x))),
                8 => {
                    s.saved = x > 0.;
                    s.request = false;
                }
                9 => {
                    s.mode = (id as usize).min(2);
                    s.intensity = y.abs().clamp(0., 100.);
                    s.mirror = y.is_sign_negative();
                    s.saved = true;
                }
                10 => {
                    s.ui.cancel();
                    s.ui.focus = None;
                }
                _ => {}
            }
            s.mode as u32
                | ((s.intensity as u32) << 2)
                | ((s.mirror as u32) << 9)
                | ((s.saved as u32) << 10)
                | ((s.request as u32) << 11)
        })
    }
}
