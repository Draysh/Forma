use forma_engine::Action;
use forma_studio::{accent::*, id, Studio};
fn main() {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_accent();
    if std::env::args().any(|a| a == "--video") {
        return record(s).unwrap();
    }
    for (w, h) in [(1280, 800), (390, 844), (300, 680), (639, 1309), (800, 680)] {
        s.resize_viewport(w as f32, h as f32, 1.);
        s.render(2.);
        s.image.save_png(format!("proof/accent-{w}.png")).unwrap();
    }
    s.apply(Action::Activate(id::THEME));
    s.resize_viewport(1080., 720., 1.25);
    s.render(2.);
    s.image.save_png("proof/accent-light.png").unwrap();
    s.apply(Action::Activate(id::THEME));
    s.apply(Action::Set(SLIDERS, 167.));
    s.resize_viewport(1080., 720., 1.);
    s.render(2.);
    s.image.save_png("proof/accent-mint.png").unwrap();
    s.show_library(4);
    s.render(2.);
    s.image.save_png("proof/accent-library.png").unwrap();
    s.show_keyboard(true);
    s.render(2.);
    s.image.save_png("proof/accent-keyboard.png").unwrap();
}

fn record(mut s: Studio) -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    s.resize_viewport(1120., 720., 1.);
    s.render(0.);
    for frame in 0..660 {
        for (start, id) in [
            (56, REMIX),
            (146, PRESETS + 2),
            (389, REMIX),
            (476, HEX),
            (583, BROWSE),
        ] {
            if (start..=start + 14).contains(&frame) {
                let a = s.ui.hit(id).unwrap().rect;
                let phase = match frame - start {
                    6 => 1,
                    14 => 2,
                    _ => 0,
                };
                s.pointer(phase, a.cx(), a.cy());
            }
        }
        for (first, last, id, from, to) in [
            (214, 280, SLIDERS, 0.44, 0.63),
            (291, 341, SLIDERS + 2, 0.71, 0.61),
        ] {
            if (first..=last).contains(&frame) {
                let a = s.ui.hit(id).unwrap().rect;
                let q = (frame - first) as f32 / (last - first) as f32;
                let value = from + (to - from) * q * q * (3. - 2. * q);
                let phase = if frame == first {
                    1
                } else if frame == last {
                    2
                } else {
                    0
                };
                s.pointer(phase, a.x + 13. + (a.w - 26.) * value, a.cy());
            }
        }
        if frame == 504 {
            let field = s.components.field(HEX).unwrap();
            field.select(0, usize::MAX);
            field.replace("#9FD4FF");
            s.submit_field(HEX)
        }
        if frame == 562 {
            s.ui.focus = None;
        }
        s.render(1. / 60.);
        out.write_all(&s.image.data()[..1120 * 720 * 4])?;
    }
    Ok(())
}
