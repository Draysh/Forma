use forma_studio::Studio;
use tiny_skia::{FillRule, LineJoin, Paint, PathBuilder, Stroke, Transform};

pub fn cursor(s: &mut Studio, x: f32, y: f32) {
    let mut path = PathBuilder::new();
    path.move_to(0., 0.);
    for &(x, y) in &[
        (0.7, 18.),
        (5.1, 13.8),
        (8.5, 20.8),
        (11.8, 19.1),
        (8.4, 12.3),
        (14.6, 12.1),
    ] {
        path.line_to(x, y);
    }
    path.close();
    let path = path.finish().unwrap();
    let tr = Transform::from_scale(s.scale, s.scale).pre_translate(x, y);
    let mut paint = Paint::default();
    paint.set_color_rgba8(0, 0, 0, 120);
    let mut edge = Stroke {
        width: 3.3,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    s.image
        .stroke_path(&path, &paint, &edge, tr.pre_translate(0., 1.), None);
    paint.set_color_rgba8(255, 255, 255, 255);
    edge.width = 2.2;
    s.image.stroke_path(&path, &paint, &edge, tr, None);
    paint.set_color_rgba8(25, 24, 28, 255);
    s.image
        .fill_path(&path, &paint, FillRule::Winding, tr, None);
}
