//! A catalog-free client. Run with cargo run --example export_panel.
//! Keep the state, Controls and Fonts for the lifetime of the host window.
use forma_engine::{
    rect, rgb, Action, Canvas, ChoiceStyle, Controls, FontStyle::Display, Fonts, Surface,
};
struct Export {
    aspect: usize,
    format: usize,
    quality: f32,
}
impl Export {
    fn update(&mut self, action: Action) {
        match action {
            Action::Activate(id @ 10..=12) => self.aspect = (id - 10) as usize,
            Action::Activate(id @ 20..=22) => self.format = (id - 20) as usize,
            Action::Set(30, value) => self.quality = value,
            _ => {}
        }
    }
    fn paint(&self, ui: &mut Controls, p: &mut Canvas, dt: f32) {
        let t = ui.theme;
        p.pixels.fill(rgb(t.paper));
        ui.begin(dt);
        p.text("Export", 25., 40., 28., Display, t.ink);
        p.badge(rect(268., 25., 86., 30.), "Ready", t.accent, t);
        ui.aspect_ratios(
            p,
            10,
            rect(26., 80., 328., 88.),
            &[(1, 1), (4, 3), (16, 9)],
            self.aspect,
        );
        ui.choices(
            p,
            20,
            rect(26., 191., 328., 42.),
            &["AVIF", "WebP", "JPEG"],
            self.format,
            ChoiceStyle::Chip,
        );
        p.status_row(
            rect(26., 254., 328., 43.),
            "Quality",
            &format!("{}%", self.quality),
            t,
        );
        ui.precise_slider(
            p,
            30,
            rect(26., 303., 328., 42.),
            "Quality",
            (0., 100.),
            self.quality,
        );
        ui.finish(p);
    }
}
fn main() {
    let mut ui = Controls::default();
    let mut state = Export {
        aspect: 0,
        format: 1,
        quality: 84.,
    };
    let mut image = Surface::new(380, 366).unwrap();
    let mut canvas = Canvas {
        pixels: &mut image,
        scale: 1.,
        fonts: &Fonts::default(),
    };
    state.paint(&mut ui, &mut canvas, 0.);
    // A real host supplies these events and schedules frames while ui.moving.
    for phase in [1, 2] {
        if let Some(action) = ui.pointer(phase, 299., 120.) {
            state.update(action)
        }
    }
    state.paint(&mut ui, &mut canvas, 1.);
    assert_eq!(state.aspect, 2);
    image.save_png("proof/export-panel.png").unwrap();
}
