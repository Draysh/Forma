use forma_engine::Action;
use forma_studio::*;
use std::time::Instant;
fn main() {
    let mut app = Studio::default();
    for width in [985, 390, 1280, 560, 755, 320] {
        app.resize(width as f32, 1.);
        app.render(0.);
        app.image.save_png(format!("proof/{width}.png")).unwrap();
    }
    app.resize(1280., 1.);
    app.render(0.);
    app.apply(Action::Activate(id::REPLAY));
    let mut times = vec![];
    for _ in 0..180 {
        let start = Instant::now();
        app.render(1. / 240.);
        times.push(start.elapsed().as_micros())
    }
    times.sort();
    println!(
        "180 CPU frames, 1280x{} px, no presentation. Median {} us, p95 {} us",
        app.image.height(),
        times[90],
        times[170]
    );
    app.key(id::KEY + 1, true);
    app.render(0.1);
    app.image.save_png("proof/pressed.png").unwrap();
    app.key(id::KEY + 1, false);
    app.apply(Action::Activate(id::THEME));
    app.render(0.1);
    app.image.save_png("proof/light.png").unwrap();
    app.show_keyboard(true);
    app.apply(Action::Activate(id::THEME));
    for (width, scale) in [(560, 2.), (390, 1.), (320, 1.)] {
        app.resize(width as f32, scale);
        app.render(2.);
        app.image
            .save_png(format!("proof/keyboard-{width}.png"))
            .unwrap();
    }
    app.resize(560., 1.);
    app.key(id::KEY + 1, true);
    app.render(0.1);
    app.image.save_png("proof/keyboard-press.png").unwrap();
    app.key(id::KEY + 1, false);
    app.apply(Action::Activate(id::THEME));
    app.apply(Action::Activate(id::SWATCH + 2));
    app.render(1.);
    app.image.save_png("proof/keyboard-light.png").unwrap();
}
