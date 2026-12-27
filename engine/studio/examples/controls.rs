use forma_engine::Action;
use forma_studio::{id::*, materials::*, Studio};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut scene = Studio::default();
    scene.show_comparison(true);
    if std::env::args().any(|s| s == "--video") {
        scene.resize(1200., 1.5);
        scene.render(0.);
        let mut out = io::stdout().lock();
        for f in 0..420 {
            match f {
                12 => scene.key(RUN, true),
                18 => scene.key(RUN, false),
                260..=306 => {
                    let r = scene.ui.hit(FIRST + STRIDE + STARS).unwrap().rect;
                    let v = (f - 260) as f32 / 46.;
                    let x = 0.68 - 0.45 * (v * std::f32::consts::PI).sin();
                    scene.pointer(
                        match f {
                            260 => 1,
                            306 => 2,
                            _ => 0,
                        },
                        r.x + 13. + (r.w - 26.) * x,
                        r.cy(),
                    );
                }
                307 => scene.pointer(0, 0., 0.),
                317 | 364 => scene.apply(Action::Activate(FIRST + FLIES)),
                _ => {}
            }
            scene.render(1. / 60.);
            out.write_all(scene.image.data())?;
        }
        return Ok(());
    }
    for (width, scale) in [(300, 1.), (390, 1.), (860, 1.), (1360, 1.), (1200, 2.)] {
        scene.resize(width as f32, scale);
        scene.render(2.);
        scene
            .image
            .save_png(format!("proof/controls-{width}.png"))
            .unwrap();
    }
    scene.apply(Action::Activate(FIRST + FLIES));
    scene.apply(Action::Activate(FIRST));
    scene.apply(Action::Set(FIRST + STARS, 35.));
    scene.render(0.106);
    scene.image.save_png("proof/controls-motion.png").unwrap();
    scene.resize(1360., 1.);
    scene.apply(Action::Activate(THEME));
    scene.render(2.);
    scene.image.save_png("proof/controls-light.png").unwrap();
    Ok(())
}
