//! A second, catalog-independent consumer. Writes a small static preview.
use forma_engine::{rect, rgb, Canvas, Controls, Fonts, Surface};

fn main() {
    let mut ui = Controls::default();
    let mut pixels = Surface::new(380, 140).unwrap();
    pixels.fill(rgb(ui.theme.paper));
    let fonts = Fonts::default();
    let mut canvas = Canvas {
        pixels: &mut pixels,
        scale: 1.,
        fonts: &fonts,
    };
    ui.begin(0.);
    ui.toggle(&mut canvas, 1, rect(24., 17., 332., 44.), "Audio", true);
    ui.slider(
        &mut canvas,
        2,
        rect(24., 74., 332., 44.),
        "Volume",
        (0., 100.),
        72.,
    );
    ui.finish(&mut canvas);
    pixels.save_png("proof/preferences.png").unwrap();
}
