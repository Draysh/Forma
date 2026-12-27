use forma_engine::Action;
use forma_studio::{focus::*, Studio};
fn main() {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_focus();
    if std::env::args().any(|a| a == "--video") {
        record(s).unwrap();
        return;
    }
    for w in [1280, 390, 300, 850] {
        s.resize(w as f32, 1.);
        s.render(0.);
        s.image.save_png(format!("proof/focus-{w}.png")).unwrap();
    }
    for (w, h) in [(375, 667), (639, 1309)] {
        s.resize_viewport(w as f32, h as f32, 1.);
        s.render(0.);
        s.image.save_png(format!("proof/focus-{w}.png")).unwrap();
    }
    s.resize_viewport(1160., 690., 1.);
    for i in 1..=2 {
        s.apply(Action::Activate(LANDSCAPE + i));
        for _ in 0..21 {
            s.render(0.05);
        }
        s.image
            .save_png(format!("proof/focus-scene-{i}.png"))
            .unwrap();
    }

    s.apply(Action::Activate(forma_studio::id::THEME));
    s.render(0.);
    s.image.save_png("proof/focus-light.png").unwrap();
    s.apply(Action::Activate(forma_studio::id::THEME));
    s.show_library(12);
    for w in [1152, 320] {
        s.resize(w as f32, 1.);
        s.render(2.);
        s.image
            .save_png(format!("proof/focus-catalog-{w}.png"))
            .unwrap();
    }
}

fn record(mut s: Studio) -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    s.resize(1280., 1.);
    s.render(0.);
    for frame in 0..780 {
        s.focus.sync(frame as f64 / 60.);
        for (start, id) in [
            (31, START),
            (142, LANDSCAPE + 1),
            (246, LANDSCAPE + 2),
            (271, DIAL),
            (353, START),
            (401, LANDSCAPE),
            (449, DIAL),
            (534, RESET_TIMER),
            (632, START),
            (743, START),
        ] {
            if (start..=start + 12).contains(&frame) {
                let a = s.ui.hit(id).unwrap().rect;
                let phase = match frame - start {
                    5 => 1,
                    12 => 2,
                    _ => 0,
                };
                s.pointer(phase, a.cx(), a.cy());
            }
        }
        if (555..=606).contains(&frame) {
            let a = s.ui.hit(MINUTES).unwrap().rect;
            let f = (frame - 555) as f32 / 51.;
            let ratio = (24. + 15. * (1. - (std::f32::consts::PI * f).cos())) / 59.;
            s.pointer(
                match frame {
                    555 => 1,
                    606 => 2,
                    _ => 0,
                },
                a.x + 13. + (a.w - 26.) * ratio,
                a.cy(),
            );
        }
        s.render(1. / 60.);
        out.write_all(s.image.data())?;
    }
    Ok(())
}
