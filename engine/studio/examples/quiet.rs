use forma_engine::Action;
use forma_studio::{id, quiet::*, Studio};
fn main() {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_quiet();
    if std::env::args().any(|a| a == "--video") {
        return record(s).unwrap();
    }
    for w in [1080, 390, 300, 770] {
        s.resize(w as f32, 1.);
        s.render(2.);
        s.image.save_png(format!("proof/quiet-{w}.png")).unwrap();
    }
    s.apply(Action::Activate(id::THEME));
    s.resize(1020., 1.25);
    s.render(2.);
    s.image.save_png("proof/quiet-light.png").unwrap();
    s.apply(Action::Activate(id::THEME));

    s.show_library(4);
    for w in [1280, 390] {
        s.resize(w as f32, 1.);
        s.render(2.);
        s.image
            .save_png(format!("proof/quiet-catalog-{w}.png"))
            .unwrap();
    }
}

fn record(mut s: Studio) -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    s.resize(1080., 1.);
    s.render(2.);
    for frame in 0..660 {
        for (start, id) in [
            (31, FROM + 2),
            (118, FROM + 2),
            (297, DAYS + 5),
            (315, DAYS + 6),
            (420, UNTIL + 2),
            (506, UNTIL + 2),
            (577, RESTORE),
        ] {
            if (start..=start + 12).contains(&frame) {
                let a = s.ui.hit(id).unwrap().rect;
                s.pointer(
                    match frame - start {
                        5 => 1,
                        12 => 2,
                        _ => 0,
                    },
                    a.cx(),
                    a.cy(),
                );
            }
        }
        if (183..=264).contains(&frame) {
            let r = s.ui.hit(UNTIL).unwrap().rect;
            let f = (frame - 183) as f32 / 81.;
            let delta = if f < 0.6 {
                2.6 * (1. - (f / 0.6 * std::f32::consts::PI).cos())
            } else {
                5.2 - 1.6 * (1. - ((f - 0.6) / 0.4 * std::f32::consts::PI).cos())
            };
            s.pointer(
                match frame {
                    183 => 1,
                    264 => 2,
                    _ => 0,
                },
                r.cx(),
                r.cy() - delta * r.h / 3.,
            );
        }
        if (362..394).contains(&frame) && frame % 5 == 2 {
            let change = s.ui.scroll_wheel(FROM + 1, 1.).unwrap();
            s.apply(change);
        }
        s.render(1. / 60.);
        out.write_all(s.image.data())?;
    }
    Ok(())
}
