use forma_studio::{library, Studio};
fn main() {
    if std::env::args().any(|arg| arg == "--video") {
        return tour();
    }
    let mut scene = Studio::default();
    for i in 0..library::COUNT {
        scene.show_library(i);
        for w in [1280, 390, 300] {
            scene.resize(w as f32, 1.);
            scene.render(2.);
            scene
                .image
                .save_png(format!("proof/library-{i}-{w}.png"))
                .unwrap();
        }
    }
}

fn tour() {
    use forma_engine::Action;
    use std::io::Write;
    let mut scene = Studio::default();
    scene.set_glass(std::env::args().any(|arg| arg == "--glass"));
    if std::env::args().any(|arg| arg == "--liquid") {
        scene.set_liquid(true);
    }
    scene.show_library(0);
    scene.resize(1280., 1.);
    scene.render(1.);
    let mut out = std::io::stdout().lock();
    for frame in 0..960 {
        let hit = match frame {
            22 => 1002,
            49 => 1101,
            72 => 1202,
            94 => 1304,
            119 => 1500,
            153 => library::NAV + 2,
            180 => 2301,
            202 => 2301,
            248 => 2400,
            295 => 2500 + 90,
            320 => library::NAV + 4,
            348 => 3422,
            370 => 3507,
            400 => 3516,
            434 => 3602,
            462 => 3701,
            495 => library::NAV + 9,
            529 => 6401,
            549 => 6501,
            569 => 6601,
            589 => 6701,
            609 => 6801,
            629 => 6901,
            667 => library::NAV + 7,
            699 => 5500,
            738 => 5601,
            786 => 5601,
            832 => library::NAV + 12,
            857 => 8200,
            883 => 8300,
            902 => 8402,
            _ => 0,
        };
        if hit != 0 {
            assert!(scene.ui.hit(hit).is_some(), "target {hit} frame {frame}");
            scene.apply(Action::Activate(hit));
        }
        if (213..=237).contains(&frame) && frame % 6 == 3 {
            let f = scene.components.field(2490).unwrap();
            f.replace(&"Cloud"[(frame - 213) / 6..(frame - 213) / 6 + 1]);
            scene.ui.focus = Some(2490)
        }
        if (259..=289).contains(&frame) && frame % 6 == 1 {
            let f = scene.components.field(2590).unwrap();
            f.replace(&"142857"[(frame - 259) / 6..(frame - 259) / 6 + 1]);
            scene.ui.focus = Some(2590)
        }
        if (722..=813).contains(&frame) {
            let t = ((frame - 722) as f32 / 91.).min(1.);
            scene.apply(Action::Set(
                5400,
                64. + 36. * (std::f32::consts::FRAC_PI_2 * t).sin(),
            ));
        }
        scene.render(1. / 60.);
        out.write_all(scene.image.data()).unwrap();
    }
}
