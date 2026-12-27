use forma_engine::Action;
use forma_studio::{components::*, id::*, Studio};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut scene = Studio::default();
    scene.show_components();
    if std::env::args().any(|a| a == "--kitten") {
        scene.resize(1120., 2.);
        scene.render(0.);
        let mut out = io::stdout().lock();
        for f in 0..360 {
            let target = match f {
                12..=65 | 240..=290 => Some(CHECK + 2),
                126..=189 => Some(PET),
                _ => None,
            };
            let phase = match f {
                35 | 144 | 258 => 1,
                41 | 152 | 265 => 2,
                _ => 0,
            };
            let (x, y) = target
                .map(|id| {
                    let r = scene.ui.hit(id).unwrap().rect;
                    (r.cx(), r.cy())
                })
                .unwrap_or((1., 1.));
            scene.pointer(phase, x, y);
            scene.render(1. / 60.);
            let stride = scene.image.width() as usize * 4;
            for row in scene.image.data().chunks_exact(stride).skip(940).take(464) {
                out.write_all(&row[1184 * 4..(1184 + 956) * 4])?;
            }
        }
        return Ok(());
    }
    if std::env::args().any(|a| a == "--video") {
        scene.resize(1120., 1.5);
        scene.render(0.);
        let mut out = io::stdout().lock();
        for f in 0..540 {
            match f {
                15 | 495 => scene.key(START, true),
                21 | 501 => scene.key(START, false),
                47 | 280 => scene.key(LOVE, true),
                52 | 286 => scene.key(LOVE, false),
                78 => scene.ui.focus = Some(TAG),
                98 | 104 | 110 | 116 | 122 => scene
                    .components
                    .tag
                    .replace(&"night"[(f - 98) / 6..(f - 98) / 6 + 1]),
                152 => {
                    scene.ui.focus = None;
                    scene.apply(Action::Activate(SHAPE))
                }
                187 => scene.ui.hover = Some(OPTIONS + 1),
                211 => scene.apply(Action::Activate(OPTIONS + 1)),
                231 => scene.ui.hover = None,
                244 | 330 | 395 | 422 => scene.apply(Action::Activate(if f == 244 {
                    CHECK + 2
                } else if f == 330 {
                    CHECK + 1
                } else {
                    CHECK
                })),
                345..=386 => {
                    let r = scene.ui.hit(AMP).unwrap().rect;
                    let fraction =
                        0.68 + 0.24 * ((f - 345) as f32 / 41. * std::f32::consts::PI).sin();
                    scene.pointer(
                        if f == 345 {
                            1
                        } else if f == 386 {
                            2
                        } else {
                            0
                        },
                        r.x + 13. + (r.w - 26.) * fraction,
                        r.cy(),
                    )
                }
                387 => scene.pointer(0, 0., 0.),
                516 => scene.apply(Action::Activate(RESTORE)),
                _ => {}
            }
            scene.render(1. / 60.);
            out.write_all(scene.image.data())?;
        }
        return Ok(());
    }
    for width in [300, 390, 639, 780, 1120, 1360] {
        scene.resize(width as f32, 1.);
        scene.render(2.);
        scene
            .image
            .save_png(format!("proof/components-{width}.png"))
            .unwrap();
    }
    scene.apply(Action::Activate(SHAPE));
    scene.render(1.);
    scene.image.save_png("proof/components-open.png").unwrap();
    scene.apply(Action::Activate(OPTIONS + 1));
    scene.apply(Action::Activate(LOVE));
    scene.apply(Action::Activate(THEME));
    scene.ui.focus = Some(NAME);
    scene.render(1.);
    scene.image.save_png("proof/components-light.png").unwrap();
    Ok(())
}
