use super::*;

// Two opposing pen strokes. The long edge and the short return share a
// tangent at the rail. The two sides always meet the rail at ±half_width.
fn stroke(p: &mut Canvas, point: impl Fn(f32, f32) -> (f32, f32)) {
    let mut path = PathBuilder::new();
    let (x, y) = point(1., -1.);
    path.move_to(x, y);
    for sign in [1_f32, -1.] {
        let at = |u, v| point(sign * u, sign * v);
        let (a, b) = at(0.75, -0.75);
        let (c, d) = at(1.08, -0.37);
        let (e, f) = at(1., 0.);
        path.cubic_to(a, b, c, d, e, f);
        let (a, b) = at(0.92, 0.37);
        let (c, d) = at(0.76, 0.86);
        let (e, f) = at(-1., 1.);
        path.cubic_to(a, b, c, d, e, f);
    }
    fill(p, path, INK);
}

pub(super) fn slider(p: &mut Canvas, s: Pose) {
    let cx = s.x + s.f * s.w;
    let width = 4.1 + 1.15 * s.press;
    let height = 13. + 2. * s.press;
    // Let the tips yield to a change in direction without moving the value.
    let lean = 3.6 - 1.65 * s.velocity;
    let gap = width + 2.6;
    let thickness = 2.5 + 0.5 * s.press;
    let mut rail = |x: f32, w: f32, color| {
        if w > 0. {
            p.round(
                rect(x, s.y - thickness * 0.5, w, thickness),
                thickness.min(w) * 0.5,
                color,
            );
        }
    };
    rail(s.x, cx - gap - s.x, ACCENT);
    rail(cx + gap, s.x + s.w - cx - gap, RAIL);
    stroke(p, |u, v| (cx + u * width - v * lean, s.y + v * height));
}

pub(super) fn histogram(p: &mut Canvas, s: Pose) {
    let pitch = s.w / (DATA.len() - 1) as f32;
    let width = (pitch * 0.67).min(14.);
    for (i, &value) in DATA.iter().enumerate() {
        let x = s.x + pitch * i as f32 - width * 0.5;
        let y = s.y - value * 68.;
        let shoulder = (width * 0.46).min(s.y - y);
        let mut bar = PathBuilder::new();
        bar.move_to(x, s.y);
        bar.line_to(x, y + shoulder);
        bar.quad_to(x, y, x + shoulder, y);
        bar.line_to(x + width, y);
        bar.line_to(x + width, s.y - shoulder);
        bar.quad_to(x + width, s.y, x + width - shoulder, s.y);
        bar.line_to(x, s.y);
        fill(p, bar, if i == s.bin { ACCENT } else { BAR });
    }
    // Turn the same stroke on its side. A small amount of spring travel
    // lives in the underline alone so the data and selection stay exact.
    let lag = ((s.follow - s.f) * s.w).clamp(-pitch * 0.2, pitch * 0.2);
    let cx = s.x + (pitch * s.bin as f32 + lag).clamp(0., s.w);
    let length = width * (0.53 + 0.08 * s.press + 0.08 * s.pulse);
    let depth = 1.9 + 0.5 * s.press;
    stroke(p, |u, v| {
        (cx - v * length, s.y + 9. - s.pulse + u * depth + v * 0.6)
    });
}
