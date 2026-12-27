//! Inspect the shared masks at 3× and their regular control size.
use forma_engine::{rgb, Canvas, Fonts, Glyph::*, Surface, Theme};
fn main() {
    let theme = Theme::default();
    let mut sheet = Surface::new(840, 420).unwrap();
    sheet.fill(rgb(theme.paper));
    let fonts = Fonts::default();
    let mut p = Canvas {
        pixels: &mut sheet,
        scale: 1.,
        fonts: &fonts,
    };
    let rows = [
        [Play, Pause, Stop, Copy, Done, HeartOutline, Heart],
        [Pencil, Hash, Sine, Triangle, Square, Bolt, Feather],
        [Bounce, Sunrise, Sunset, Moon, Hills, Star, Cat],
    ];
    for (j, row) in rows.iter().enumerate() {
        for (i, &icon) in row.iter().enumerate() {
            let x = 84. + 112. * i as f32;
            let y = 65. + 125. * j as f32;
            let ink = if matches!(icon, Heart | Bolt | Cat) {
                theme.accent
            } else {
                theme.ink
            };
            p.glyph(icon, x, y, 54., ink);
            p.glyph(icon, x, y + 54., 18., ink);
        }
    }
    sheet.save_png("proof/icons.png").unwrap();
}
