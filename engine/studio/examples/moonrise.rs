//! Replay deterministic pointer input through the real Studio surface.
use forma_engine::{Action, Id};
use forma_studio::{moonrise::*, Studio};
use std::io::{self, Write};
#[path = "support/cursor.rs"]
mod cursor;
use cursor::cursor;

fn main() -> io::Result<()> {
    let mut s = Studio::default();
    s.show_moonrise();
    s.resize_viewport(560., 700., 2.);
    s.render(1.);
    let video = std::env::args().any(|a| a == "--video");
    if !video {
        for (w, h) in [(300, 680), (390, 844), (430, 780), (560, 700), (1280, 800)] {
            s.resize_viewport(w as f32, h as f32, 2.);
            s.render(2.);
            s.image.save_png(format!("moonrise-{w}.png")).unwrap();
        }
        s.resize_viewport(560., 700., 2.);
        s.apply(Action::Activate(MODE));
        s.render(2.);
        s.image.save_png("moonrise-light.png").unwrap();
        s.apply(Action::Activate(MODE + 1));
        s.render(2.);
    }
    let mut out = io::stdout().lock();
    let mut from = (573., 552.);
    let mut frame = 0;
    let mut play =
        |s: &mut Studio, id: Id, fx: f32, fy: f32, frames: u32, phase: u8| -> io::Result<()> {
            let to = if id == 0 {
                (fx, fy)
            } else {
                let r = s.ui.hit(id).expect("visible control").rect;
                (r.x + fx * r.w, r.y + fy * r.h)
            };
            for i in 1..=frames {
                let t = i as f32 / frames as f32;
                let u = t * t * t * (10. + t * (-15. + 6. * t));
                let x = from.0 + (to.0 - from.0) * u;
                let y = from.1 + (to.1 - from.1) * u;
                s.pointer(if i == 1 { phase } else { 0 }, x, y);
                s.render(1. / 60.);
                if video {
                    cursor(s, x, y);
                    out.write_all(s.image.data())?;
                } else if [95, 150, 333, 445, 451, 480, 519, 550, 733, 859, 890].contains(&frame) {
                    s.image.save_png(format!("gesture-{frame}.png")).unwrap();
                }
                frame += 1;
            }
            from = to;
            Ok(())
        };
    play(&mut s, 0, 573., 552., 47, 0)?;
    play(&mut s, SIZE, 2. / 3., 0.55, 41, 0)?;
    play(&mut s, SIZE, 2. / 3., 0.55, 19, 1)?;
    play(&mut s, SIZE, 0.22, 0.55, 53, 0)?;
    play(&mut s, SIZE, 0.98, 0.55, 68, 0)?;
    play(&mut s, SIZE, 0.84, 0.55, 29, 0)?;
    play(&mut s, SIZE, 0.84, 0.55, 16, 2)?;
    play(&mut s, CONTRAST, 0.85, 0.53, 39, 0)?;
    play(&mut s, CONTRAST, 0.85, 0.53, 11, 1)?;
    play(&mut s, CONTRAST, 0.95, 0.53, 27, 0)?;
    play(&mut s, CONTRAST, 0.95, 0.53, 22, 2)?;
    play(&mut s, CONTRAST, 0.95, 0.53, 9, 1)?;
    play(&mut s, CONTRAST, 0.95, 0.53, 22, 2)?;
    play(&mut s, ACCENT, 0.87, 0.59, 32, 0)?;
    play(&mut s, ACCENT, 0.87, 0.59, 9, 1)?;
    play(&mut s, ACCENT, 0.87, 0.59, 24, 2)?;
    play(&mut s, OPTION + 7, 0.52, 0.5, 49, 0)?;
    play(&mut s, OPTION + 7, 0.52, 0.5, 10, 1)?;
    play(&mut s, OPTION + 7, 0.52, 0.5, 46, 2)?;
    play(&mut s, DEFAULT, 0.09, 0.52, 37, 0)?;
    play(&mut s, DEFAULT, 0.09, 0.52, 8, 1)?;
    play(&mut s, DEFAULT, 0.09, 0.52, 20, 2)?;
    play(&mut s, DEFAULT, 0.09, 0.52, 8, 1)?;
    play(&mut s, DEFAULT, 0.09, 0.52, 23, 2)?;
    play(&mut s, COPY, 0.52, 0.65, 56, 0)?;
    play(&mut s, RESET, 0.58, 0.62, 42, 0)?;
    play(&mut s, RESET, 0.58, 0.62, 10, 1)?;
    play(&mut s, RESET, 0.58, 0.62, 30, 2)?;
    play(&mut s, APPLY, 0.72, 0.6, 53, 0)?;
    play(&mut s, APPLY, 0.72, 0.6, 13, 1)?;
    play(&mut s, APPLY, 0.72, 0.6, 22, 2)?;
    play(&mut s, 0, 576., 661., 35, 0)?;
    play(&mut s, 0, 576., 661., 94, 0)
}
