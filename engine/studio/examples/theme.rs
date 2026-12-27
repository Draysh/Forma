use forma_engine::Action;
use forma_studio::{designer::*, id, Studio};
fn main() {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_designer();
    if std::env::args().any(|a| a == "--video") {
        return record(s).unwrap();
    }
    std::fs::write("proof/theme-preset.rs", s.theme_source()).unwrap();
    for (w, h) in [(1280, 800), (390, 844), (300, 660), (639, 1309), (858, 668)] {
        s.resize_viewport(w as f32, h as f32, 1.);
        s.render(3.);
        s.image.save_png(format!("proof/theme-{w}.png")).unwrap();
    }
    s.resize_viewport(1120., 720., 1.25);
    s.set_ink(0x7ae7d2);
    s.apply(Action::Activate(RESPONSE));
    s.render(3.);
    s.image.save_png("proof/theme-mint.png").unwrap();
    s.apply(Action::Activate(LIGHTS));
    s.apply(Action::Activate(id::THEME));
    s.render(3.);
    s.image.save_png("proof/theme-light.png").unwrap();
    std::fs::write("proof/theme-mint.rs", s.theme_source()).unwrap();
    s.apply(Action::Activate(id::THEME));
    s.show_keyboard(true);
    s.render(3.);
    s.image.save_png("proof/theme-keyboard.png").unwrap();
    s.show_library(12);
    s.render(3.);
    s.image.save_png("proof/theme-library.png").unwrap();
}

fn record(mut s: Studio) -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    s.resize_viewport(1120., 720., 1.);
    s.render(2.);
    for frame in 0..960 {
        for (start, id) in [
            (31, LIGHTS),
            (110, SCENE),
            (317, MATERIAL),
            (373, MATERIAL + 1),
            (433, MATERIAL + 2),
            (492, RESPONSE),
            (546, MIX),
            (614, forma_studio::accent::REMIX),
            (706, forma_studio::accent::PRESETS + 2),
            (786, forma_studio::accent::BROWSE),
            (870, RESPONSE + 1),
        ] {
            if (start..=start + 12).contains(&frame) {
                let r = s.ui.hit(id).unwrap().rect;
                s.pointer(
                    match frame - start {
                        5 => 1,
                        12 => 2,
                        _ => 0,
                    },
                    r.cx(),
                    r.cy(),
                );
            }
        }
        if (189..=300).contains(&frame) {
            let r = s.ui.hit(SKY).unwrap().rect;
            let q = (frame - 189) as f32 / 111.;
            let v = 0.72 - 0.58 * (q * std::f32::consts::PI).sin().powi(2);
            s.pointer(
                if frame == 189 {
                    1
                } else if frame == 300 {
                    2
                } else {
                    0
                },
                r.x + 13. + (r.w - 26.) * v,
                r.cy(),
            );
        }
        s.render(1. / 60.);
        out.write_all(&s.image.data()[..1120 * 720 * 4])?;
    }
    Ok(())
}
