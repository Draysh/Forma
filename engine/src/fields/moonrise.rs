//! Moonrise optical variants. Keep outlines even and use one complete
//! confirmation mark at every size and every stage of a selection.
use crate::{rgb, Canvas, Glyph, Ink};
use tiny_skia::{FillRule, Paint, PathBuilder, Transform};

fn contour(b: &mut PathBuilder, points: &[(f32, f32)]) {
    b.move_to(points[0].0, points[0].1);
    for &(x, y) in &points[1..] {
        b.line_to(x, y);
    }
    b.close();
}

fn heart(b: &mut PathBuilder, outline: bool) {
    // The full and outline states share the same symmetric silhouette.
    b.move_to(10., 18.8);
    b.cubic_to(8.7, 16., 0.7, 12.5, 0.7, 6.7);
    b.cubic_to(0.7, 1.1, 7.4, -0.5, 10., 4.7);
    b.cubic_to(12.6, -0.5, 19.3, 1.1, 19.3, 6.7);
    b.cubic_to(19.3, 12.5, 11.3, 16., 10., 18.8);
    b.close();
    if outline {
        b.move_to(10., 15.9);
        b.cubic_to(8., 13.9, 2.6, 10.5, 2.6, 6.7);
        b.cubic_to(2.6, 2.9, 7.1, 2., 10., 7.8);
        b.cubic_to(12.9, 2., 17.4, 2.9, 17.4, 6.7);
        b.cubic_to(17.4, 10.5, 12., 13.9, 10., 15.9);
        b.close();
    }
}

fn dial(b: &mut PathBuilder, position: f32) {
    // Concentric arcs leave the same bezel thickness at all three speeds.
    b.move_to(2., 16.);
    b.cubic_to(-2.2, 9.7, 2.8, 2.1, 10., 2.1);
    b.cubic_to(17.2, 2.1, 22.2, 9.7, 18., 16.);
    b.line_to(16.3, 14.9);
    b.cubic_to(19.6, 9.9, 15.7, 4.1, 10., 4.1);
    b.cubic_to(4.3, 4.1, 0.4, 9.9, 3.7, 14.9);
    b.close();
    let (s, c) = (position * 0.98).sin_cos();
    let point = |x: f32, y: f32| (10. + x * c - y * s, 12.8 + x * s + y * c);
    let (x, y) = point(-1., -6.8);
    b.move_to(x, y);
    let (x, y) = point(1., -6.8);
    b.line_to(x, y);
    let (x, y) = point(1., 0.);
    b.line_to(x, y);
    let (x1, y1) = point(1., 1.33);
    let (x2, y2) = point(-1., 1.33);
    let (x, y) = point(-1., 0.);
    b.cubic_to(x1, y1, x2, y2, x, y);
    b.close();
}

impl Canvas<'_> {
    fn imprint(&mut self, b: PathBuilder, x: f32, y: f32, size: f32, color: tiny_skia::Color) {
        let scale = self.scale * size / 20.;
        let t = Transform::from_row(
            scale,
            0.,
            0.,
            scale,
            x * self.scale - 10. * scale,
            y * self.scale - 10. * scale,
        );
        let mut paint = Paint::default();
        paint.set_color(color);
        if let Some(path) = b.finish() {
            self.pixels
                .fill_path(&path, &paint, FillRule::EvenOdd, t, None);
        }
    }

    /// Optical variants for Moonrise. Other named marks and host masks
    /// retain the standard artwork and use the same logical coordinates.
    pub fn moonrise_glyph(&mut self, glyph: Glyph, x: f32, y: f32, size: f32, ink: Ink) {
        use Glyph::*;
        let mut b = PathBuilder::new();
        match glyph {
            Heart | HeartOutline => heart(&mut b, glyph == HeartOutline),
            Done => return self.moonrise_check(x, y, size, 1., ink),
            Play => contour(&mut b, &[(4., 1.3), (18.2, 10.), (4., 18.7)]),
            Pause => {
                for left in [4., 12.] {
                    contour(
                        &mut b,
                        &[(left, 2.), (left + 4., 2.), (left + 4., 18.), (left, 18.)],
                    );
                }
            }
            _ => return self.glyph(glyph, x, y, size, ink),
        }
        self.imprint(b, x, y, size, rgb(ink));
    }

    // Both the trigger and the popup use the outer field as their origin.
    // Return the common text inset, giving the label priority in tight spaces.
    pub(super) fn field_mark(&mut self, glyph: Glyph, field: crate::Rect, y: f32, ink: Ink) -> f32 {
        if field.w < 144. {
            return field.x + 16.;
        }
        let x = field.x + 26.;
        // These three values encode the existing speed presets.
        let position = match glyph {
            Glyph::Feather => -1.,
            Glyph::Bolt => 0.,
            Glyph::Bounce => 1.,
            _ => {
                self.moonrise_glyph(glyph, x, y, 20., ink);
                return field.x + 48.;
            }
        };
        let mut b = PathBuilder::new();
        dial(&mut b, position);
        self.imprint(b, x, y, 20., rgb(ink));
        field.x + 48.
    }

    pub(super) fn field_tick(&mut self, x: f32, y: f32, amount: f32, ink: Ink) {
        self.moonrise_check(x, y, 16., amount, ink)
    }

    /// Bring the entire confirmation into view. The two arms have equal
    /// weight throughout. A value of zero hides the mark and one settles it.
    pub fn moonrise_check(&mut self, x: f32, y: f32, size: f32, amount: f32, ink: Ink) {
        if amount <= 0. || !amount.is_finite() || size <= 0. {
            return;
        }
        let f = amount.min(1.);
        let mut b = PathBuilder::new();
        // Both arms are at 45 degrees with perpendicular ends.
        contour(
            &mut b,
            &[
                (1., 10.),
                (2.8, 8.2),
                (7.5, 12.9),
                (17.2, 3.2),
                (19., 5.),
                (7.5, 16.5),
            ],
        );
        let mut color = rgb(ink);
        color.set_alpha((f * 1.6).min(1.));
        self.imprint(b, x, y, size * (1. - 0.28 * (1. - f).powi(2)), color);
    }
}

#[test]
fn heart_adds_ink_inside_the_same_outline() {
    let fonts = crate::Fonts::default();
    for size in [18, 20, 25, 30, 40] {
        let render = |glyph| {
            let mut pixels = crate::Surface::new(size, size).unwrap();
            let mut p = Canvas {
                pixels: &mut pixels,
                scale: size as f32 / 20.,
                fonts: &fonts,
            };
            p.moonrise_glyph(glyph, 10., 10., 20., 0xffffff);
            pixels
                .pixels()
                .iter()
                .map(|px| px.alpha())
                .collect::<Vec<_>>()
        };
        let empty = render(Glyph::HeartOutline);
        let full = render(Glyph::Heart);
        let mid = (size / 2 * (size + 1)) as usize;
        assert_eq!((empty[mid], full[mid]), (0, 255));
        assert!(empty.iter().zip(full).all(|(&a, b)| a <= b));
    }
}

#[test]
fn moonrise_dropdown_and_selected_row_share_the_same_mark() {
    use crate::{rect, Controls, Item};
    use Glyph::*;
    let fonts = crate::Fonts::default();
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    ui.reduced = true;
    let mut marks = std::collections::HashSet::new();
    for glyph in [Sine, Triangle, Square, Feather, Bolt, Bounce] {
        let mut pixels = crate::Surface::new(220, 180).unwrap();
        let mut p = Canvas {
            pixels: &mut pixels,
            scale: 1.,
            fonts: &fonts,
        };
        let item = Item::new("Value", glyph);
        let field = rect(0., 0., 220., 48.);
        ui.begin(1.);
        ui.dropdown(&mut p, 1, field, "Setting", item, true);
        ui.dropdown_menu(&mut p, 2, field, &[item], 0, true);
        ui.finish(&mut p);
        let silhouette = |cy: usize| {
            let mut mask = Vec::new();
            for y in cy - 10..cy + 10 {
                let row = &pixels.pixels()[y * 220..][..220];
                mask.extend(row[16..36].iter().map(|px| *px != row[12]));
            }
            mask
        };
        let mark = silhouette(24);
        assert!(mark.iter().any(|&v| v));
        assert_eq!(mark, silhouette(88), "{glyph:?}");
        assert!(marks.insert(mark), "{glyph:?} repeated another icon");
    }
}

#[test]
fn confirmation_appears_whole_and_matches_the_action_icon() {
    let fonts = crate::Fonts::default();
    for size in [16, 18, 35] {
        let render = |amount: Option<f32>| {
            let mut pixels = crate::Surface::new(size, size).unwrap();
            let mut p = Canvas {
                pixels: &mut pixels,
                scale: 1.,
                fonts: &fonts,
            };
            let center = size as f32 * 0.5;
            if let Some(f) = amount {
                p.moonrise_check(center, center, size as f32, f, 0xffffff);
            } else {
                p.moonrise_glyph(Glyph::Done, center, center, size as f32, 0xffffff);
            }
            pixels
        };
        assert!(render(Some(0.)).pixels().iter().all(|px| px.alpha() == 0));
        assert_eq!(render(None).data(), render(Some(1.)).data());
        // Both outer quarters already contain ink in the first visible frame.
        for f in [0.12, 0.35, 0.6, 1.] {
            let frame = render(Some(f));
            let ink_in = |mut xs: std::ops::Range<u32>| {
                xs.any(|x| (0..size).any(|y| frame.pixel(x, y).unwrap().alpha() > 0))
            };
            assert!(ink_in(0..size / 4) && ink_in(size * 3 / 4..size));
        }
    }
}
