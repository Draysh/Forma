use forma_engine::Action;
use forma_studio::{components::SHAPE, id::THEME, Studio};
fn save(s: &mut Studio, name: &str, w: f32) {
    s.resize(w, 1.);
    s.render(2.);
    let style = if s.ui.theme.liquid { "liquid" } else { "glass" };
    s.image
        .save_png(format!("proof/{style}-{name}.png"))
        .unwrap();
}
fn main() {
    let mut scene = Studio::default();
    scene.set_liquid(std::env::args().any(|a| a == "--liquid"));
    if std::env::args().any(|a| a == "--video") {
        return keyboard(scene);
    }
    scene.show_library(0);
    save(&mut scene, "library", 1280.);
    save(&mut scene, "mobile", 390.);
    scene.show_keyboard(true);
    save(&mut scene, "keyboard", 390.);
    scene.show_components();
    save(&mut scene, "components", 1120.);
    scene.apply(Action::Activate(SHAPE));
    save(&mut scene, "menu", 1120.);
    scene.apply(Action::Activate(THEME));
    save(&mut scene, "light", 1120.);
}

// Same pointer path in both materials. Emit 780 × 1416 RGBA at 60 fps.
fn keyboard(mut s: Studio) {
    use forma_studio::id::{KEY, LIGHTS, PRESET};
    use std::io::Write;
    s.show_keyboard(true);
    s.resize(390., 2.);
    s.render(2.);
    let mut out = std::io::stdout().lock();
    for frame in 0..360 {
        if (12..=135).contains(&frame) {
            let from = s.ui.hit(KEY).unwrap().rect;
            let to = s.ui.hit(KEY + 3).unwrap().rect;
            let t = (frame - 12) as f32 / 123.;
            let x = from.x + (to.right() - from.x) * t;
            let y = from.y + 12. + t * 12.;
            let phase = match frame {
                28 | 59 | 89 | 120 => 1,
                33 | 64 | 94 | 125 => 2,
                _ => 0,
            };
            s.pointer(phase, x, y);
        } else {
            for (at, id) in [
                (154, PRESET + 2),
                (200, PRESET),
                (246, LIGHTS),
                (290, LIGHTS),
            ] {
                let b = s.ui.hit(id).unwrap().rect;
                let x = if id == LIGHTS {
                    b.right() - 26.
                } else {
                    b.cx()
                };
                match frame - at {
                    0 => s.pointer(0, x, b.cy()),
                    6 => s.pointer(1, x, b.cy()),
                    13 => s.pointer(2, x, b.cy()),
                    23 => s.pointer(0, -1., -1.),
                    _ => {}
                }
            }
        }
        s.render(1. / 60.);
        out.write_all(s.image.data()).unwrap();
    }
}
