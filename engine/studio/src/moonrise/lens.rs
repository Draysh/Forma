//! The appearance editor uses the same optical pass as the component library.
use forma_engine::{moonrise_surface, Canvas, Ink, Rect, Theme};

pub(super) fn lens(
    p: &mut Canvas,
    r: Rect,
    radius: f32,
    accent: Ink,
    energy: f32,
    light: bool,
    frost: f32,
) {
    moonrise_surface(p, r, radius, theme(light, accent), energy, frost);
}

fn theme(light: bool, accent: Ink) -> Theme {
    Theme {
        glass: true,
        liquid: true,
        ..Theme::new(light, accent)
    }
}
