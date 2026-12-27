use forma_engine::Action;
use forma_studio::{postcards::*, Studio};
fn main() {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_postcards();
    if std::env::args().any(|a| a == "--video") {
        return record(s).unwrap();
    }
    for (w, h) in [
        (1280, 800),
        (390, 844),
        (900, 600),
        (300, 660),
        (830, 600),
        (639, 1309),
    ] {
        s.resize_viewport(w as f32, h as f32, 1.);
        for i in 0..4 {
            s.apply(Action::Activate(PAGE + i));
            s.render(2.);
            let name = if i == 0 {
                format!("{w}")
            } else {
                format!("{w}-{i}")
            };
            s.image
                .save_png(format!("proof/postcards-{name}.png"))
                .unwrap();
        }
    }
    s.resize_viewport(1120., 720., 1.);
    for (id, name) in [
        (PAGE, "home"),
        (RAIL, "rail"),
        (PALETTE, "search"),
        (MORE, "menu"),
    ] {
        s.apply(Action::Activate(id));
        s.render(1.);
        s.image
            .save_png(format!("proof/postcards-{name}.png"))
            .unwrap();
        s.cancel();
        s.render(1.);
    }
}
fn record(mut s: Studio) -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    s.resize_viewport(1120., 720., 1.);
    s.render(3.);
    for frame in 0..900 {
        for (start, id) in [
            (12, ART),
            (85, LIGHTS),
            (145, LIGHTS),
            (298, PALETTE),
            (352, SEARCH + 5),
            (402, RAIL),
            (466, PAGE + 1),
            (497, TAGS),
            (540, UNDO),
            (589, PAGE + 2),
            (636, RECORD),
            (736, PAGE + 3),
            (785, EXPORT),
            (822, EXPORT),
            (857, PAGE),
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
        if (213..=277).contains(&frame) {
            let r = s.ui.hit(POSITION).unwrap().rect;
            let q = (frame - 213) as f32 / 64.;
            let value = 0.48 + 0.36 * (q * 5.4).sin();
            s.pointer(
                if frame == 213 {
                    1
                } else if frame == 277 {
                    2
                } else {
                    0
                },
                r.x + 13. + (r.w - 26.) * value,
                r.cy(),
            );
        }
        if frame == 692 {
            s.postcard_key('R', false, true, false);
        }
        if frame % 39 == 0 && !(213..=277).contains(&frame) {
            s.pointer(0, 0., 0.);
        }
        s.render(1. / 60.);
        out.write_all(&s.image.data()[..1120 * 720 * 4])?;
    }
    Ok(())
}
