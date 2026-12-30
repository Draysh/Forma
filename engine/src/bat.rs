//! The Moonrise silhouette. Keep its 160 × 90 outline in sync with web/moonrise.svg.
use crate::{rgb, Canvas, Ink, Rect};
use tiny_skia::{FillRule, Paint, PathBuilder, Transform};

impl Canvas<'_> {
    /// Center the one-color bat in the supplied box, preserving its aspect ratio.
    pub fn moonrise_bat(&mut self, r: Rect, ink: Ink) {
        let scale = self.scale * (r.w / 160.).min(r.h / 90.);
        if scale <= 0. {
            return;
        }
        let mut path = PathBuilder::new();
        path.move_to(80., 90.);
        path.cubic_to(75., 68., 64., 54., 48., 68.);
        path.cubic_to(47., 52., 35., 41., 18., 49.);
        path.cubic_to(23., 32., 17., 13., 0., 0.);
        path.cubic_to(35., 4., 53., 24., 69., 36.);
        path.line_to(68., 12.);
        path.line_to(77., 23.);
        path.quad_to(80., 22., 83., 23.);
        path.line_to(92., 12.);
        path.line_to(91., 36.);
        path.cubic_to(107., 24., 125., 4., 160., 0.);
        path.cubic_to(143., 13., 137., 32., 142., 49.);
        path.cubic_to(125., 41., 113., 52., 112., 68.);
        path.cubic_to(96., 54., 85., 68., 80., 90.);
        path.close();

        let mut paint = Paint::default();
        paint.set_color(rgb(ink));
        let transform = Transform::from_row(
            scale,
            0.,
            0.,
            scale,
            r.cx() * self.scale - 80. * scale,
            r.cy() * self.scale - 45. * scale,
        );
        self.pixels.fill_path(
            &path.finish().expect("fixed bat outline"),
            &paint,
            FillRule::Winding,
            transform,
            None,
        );
    }
}
