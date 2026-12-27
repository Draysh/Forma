use forma_engine::Action;
use forma_studio::{id, nightfall::*, Studio};
fn main() {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_nightfall();
    if std::env::args().any(|a| a == "--video") {
        return record(s).unwrap();
    }
    for (w, h) in [
        (1280, 800),
        (390, 844),
        (300, 660),
        (900, 600),
        (639, 1309),
        (830, 600),
        (1440, 900),
    ] {
        s.resize_viewport(w as f32, h as f32, 1.);
        s.render(3.);
        s.image
            .save_png(format!("proof/nightfall-{w}.png"))
            .unwrap();
    }
    s.resize_viewport(1120., 720., 1.25);
    s.apply(Action::Activate(DENSITY));
    s.apply(Action::Set(LEVEL, 40.));
    s.render(2.);
    s.image.save_png("proof/nightfall-compact.png").unwrap();
    s.apply(Action::Activate(RESET));
    s.render(1.);
    s.image.save_png("proof/nightfall-dialog.png").unwrap();
    s.cancel();
    s.apply(Action::Activate(id::THEME));
    s.apply(Action::Activate(DENSITY + 2));
    s.render(2.);
    s.nightfall.list.scroll(300.);
    s.render(2.);
    s.image.save_png("proof/nightfall-light.png").unwrap();
}

fn record(mut s: Studio) -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    s.resize_viewport(1120., 720., 1.);
    s.render(3.);
    for frame in 0..900 {
        for (start, id) in [
            (12, SCENE),
            (92, SWITCH + 1),
            (156, SWITCH + 1),
            (315, DENSITY),
            (443, SWITCH + 5),
            (541, SAVE),
            (618, RESET),
            (683, CONFIRM),
            (753, REVERT),
            (814, DENSITY + 1),
        ] {
            if (start..=start + 12).contains(&frame) {
                let r = s.ui.hit(id).unwrap().rect;
                assert!(r.h > 10., "{id}");
                s.pointer(
                    match frame - start {
                        4 => 1,
                        12 => 2,
                        _ => 0,
                    },
                    r.cx(),
                    r.cy(),
                );
            }
        }
        if (206..=291).contains(&frame) {
            let r = s.ui.hit(LEVEL).unwrap().rect;
            let q = (frame - 206) as f32 / 85.;
            let value = 0.96 - 0.77 * (q * 2.35).sin().powi(2);
            s.pointer(
                if frame == 206 {
                    1
                } else if frame == 291 {
                    2
                } else {
                    0
                },
                r.x + 13. + (r.w - 26.) * value,
                r.cy(),
            );
        }
        if frame == 384 {
            s.nightfall.list.scroll(450.);
        }
        if frame == 794 {
            s.nightfall.list.scroll(-450.);
        }
        if [26, 107, 174, 334, 470, 571, 698, 770, 845].contains(&frame) {
            s.pointer(0, 0., 0.);
        }
        s.render(1. / 60.);
        out.write_all(&s.image.data()[..1120 * 720 * 4])?;
    }
    Ok(())
}
