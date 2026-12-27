use forma_engine::Action;
use forma_studio::{id::*, materials::*, Studio};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut scene = Studio::default();
    scene.show_materials();
    if std::env::args().any(|a| a == "--video") {
        scene.resize(1360., 1.);
        scene.render(0.);
        let mut out = io::stdout().lock();
        for frame in 0..480 {
            match frame {
                19 | 357 => scene.apply(Action::Activate(DEMO)),
                79 => scene.apply(Action::Activate(FIRST)),
                154 => scene.apply(Action::Activate(FIRST + 2)),
                218 | 302 => scene.apply(Action::Activate(FIRST + FLIES)),
                245 => scene.apply(Action::Activate(FIRST + 1)),
                315..=344 => scene.apply(Action::Set(FIRST + STARS, 68. + (frame - 315) as f32)),
                401..=430 => scene.apply(Action::Set(FIRST + STARS, 97. - (frame - 401) as f32)),
                _ => {}
            }
            scene.render(1. / 60.);
            out.write_all(scene.image.data())?;
        }
        return Ok(());
    }
    for (width, scale) in [(320, 1.), (390, 1.), (910, 1.), (1360, 1.), (1440, 2.)] {
        scene.resize(width as f32, scale);
        scene.render(2.);
        scene
            .image
            .save_png(format!("proof/materials-{width}.png"))
            .unwrap();
    }
    scene.apply(Action::Activate(DEMO));
    scene.render(0.45);
    scene.image.save_png("proof/materials-pressed.png").unwrap();
    for (i, name) in [(0, "dusk"), (2, "dawn")] {
        scene.apply(Action::Activate(FIRST + i));
        scene.render(2.);
        scene
            .image
            .save_png(format!("proof/materials-{name}.png"))
            .unwrap();
    }

    scene.resize(1360., 1.);
    scene.apply(Action::Activate(THEME));
    scene.apply(Action::Activate(FIRST + FLIES));
    scene.render(2.);
    scene.image.save_png("proof/materials-light.png").unwrap();
    Ok(())
}
