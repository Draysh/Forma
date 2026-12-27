use forma_engine::Action::{Activate, Set};
use forma_studio::{designer, id, system::*, Studio};
fn shot(s: &mut Studio, name: &str, w: u32, h: u32, scale: f32) {
    s.resize_viewport(w as f32, h as f32, scale);
    s.render(3.);
    s.image
        .save_png(format!("proof/system-{name}.png"))
        .unwrap();
}
fn main() {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_system();
    if std::env::args().any(|a| a == "--video") {
        return record(s).unwrap();
    }
    for (w, h) in [
        (1280, 800),
        (390, 844),
        (300, 660),
        (639, 1309),
        (858, 668),
        (900, 600),
    ] {
        shot(&mut s, &w.to_string(), w, h, 1.);
    }
    s.apply(Activate(DENSITY));
    s.apply(Activate(CORNERS));
    s.apply(Activate(OPTICS));
    s.apply(Activate(TEXT));
    s.apply(Activate(PLAYFUL));
    s.set_ink(0x7ae7d2);
    shot(&mut s, "compact", 1120, 720, 1.25);
    std::fs::write("proof/system-compact.rs", s.theme_source()).unwrap();
    s.show_keyboard(true);
    shot(&mut s, "keyboard", 1080, 720, 1.);
    s.show_library(12);
    shot(&mut s, "library", 1120, 800, 1.);
    s.show_reel();
    shot(&mut s, "reel", 1280, 800, 1.);
    s.show_system();
    for base in [DENSITY, TEXT, CORNERS, OPTICS] {
        s.apply(Activate(base + 2))
    }
    s.apply(Activate(PLAYFUL));
    s.apply(Activate(id::THEME));
    s.apply(Set(TUNE, 46.));
    shot(&mut s, "light", 1280, 800, 1.);
    shot(&mut s, "spacious", 300, 660, 1.);
    s.show_designer();
    shot(&mut s, "theme", 1280, 800, 1.);
    s.show_reel();
    shot(&mut s, "reel-light", 900, 600, 1.);
}
fn record(mut s: Studio) -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    s.resize_viewport(1120., 720., 1.);
    s.render(2.);
    for f in 0..960 {
        for (start, id) in [
            (20, SCAN),
            (92, DENSITY),
            (147, CORNERS),
            (181, OPTICS),
            (264, TEXT + 2),
            (329, DENSITY + 2),
            (390, CORNERS + 2),
            (444, OPTICS + 2),
            (497, PLAYFUL),
            (554, POWER),
            (613, PLAYFUL),
            (673, POWER),
            (733, RESET),
            (803, designer::OPEN),
            (878, OPEN),
        ] {
            if (start..=start + 12).contains(&f) {
                let r = s.ui.hit(id).unwrap().rect;
                s.pointer(
                    if f == start + 4 {
                        1
                    } else if f == start + 12 {
                        2
                    } else {
                        0
                    },
                    r.cx(),
                    r.cy(),
                );
            }
        }
        if (200..=260).contains(&f) {
            let r = s.ui.hit(TUNE).unwrap().rect;
            let v =
                0.89 - 0.66 * (0.5 - 0.5 * ((f - 200) as f32 / 60. * std::f32::consts::PI).cos());
            s.pointer(
                if f == 200 {
                    1
                } else if f == 260 {
                    2
                } else {
                    0
                },
                r.x + 13. + (r.w - 26.) * v,
                r.cy(),
            );
        }
        s.render(1. / 60.);
        if f == 261 {
            assert!(matches!(
                s.ui.hit(TUNE).unwrap().role,
                forma_engine::Role::Slider { value: 23., .. }
            ));
        }
        out.write_all(&s.image.data()[..1120 * 720 * 4])?;
    }
    Ok(())
}
