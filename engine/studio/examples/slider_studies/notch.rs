//! A cut-paper bookmark. Its shoulders yield to motion while the point
//! of the incision remains on the exact value.
use super::*;

fn bookmark(p: &mut Canvas, r: Rect, depth: f32, drift: f32) {
    let mut path = PathBuilder::new();
    let l = r.x + drift;
    let h = r.right() + drift;
    let radius = r.w * 0.26;
    let bottom = r.bottom();
    path.move_to(l, r.y + radius);
    path.quad_to(l, r.y, l + radius, r.y);
    path.line_to(h - radius, r.y);
    path.quad_to(h, r.y, h, r.y + radius);
    // Keep the cut crisp, with a little relief at the tips.
    path.line_to(r.right(), bottom - 0.8);
    path.quad_to(r.right(), bottom + 0.4, r.right() - 0.9, bottom - 0.4);
    path.line_to(r.cx(), bottom - depth);
    path.line_to(r.x + 0.9, bottom - 0.4);
    path.quad_to(r.x, bottom + 0.4, r.x, bottom - 0.8);
    fill(p, path, INK);
}

pub(super) fn slider(p: &mut Canvas, s: Pose) {
    let x = s.x + s.f * s.w;
    let half = 6.5 + 1.6 * s.press;
    let edge = half + 3.;
    let height = 4. + s.press;
    let top = s.y - height * 0.5;
    p.round(rect(s.x, top, x - edge - s.x, height), height * 0.5, ACCENT);
    p.round(
        rect(x + edge, top, s.x + s.w - x - edge, height),
        height * 0.5,
        RAIL,
    );

    let lift = s.press * (1.4 + s.velocity.abs());
    bookmark(
        p,
        rect(x - half, s.y - 14. + lift, 2. * half, 26. - lift),
        5.5 + 3.5 * s.press,
        -1.6 * s.velocity,
    );
}

pub(super) fn histogram(p: &mut Canvas, s: Pose) {
    let pitch = s.w / (DATA.len() - 1) as f32;
    let width = (pitch * 0.68).min(15.);
    for (i, &datum) in DATA.iter().enumerate() {
        let x = s.x + pitch * i as f32;
        let height = 68. * datum;
        let color = if i == s.bin { ACCENT } else { BAR };
        p.round(
            rect(x - width * 0.5, s.y - height, width, height),
            2.,
            color,
        );
    }

    // Register the cut immediately. Only the broad edge of the bookmark
    // follows the hand with a short delay, never the selected data bar.
    let x = s.x + pitch * s.bin as f32;
    let drift = ((s.follow - s.f) * s.w * 0.26).clamp(-2., 2.);
    let half = (width * 0.42 + s.press).min(8.);
    let height = 11. + 2. * s.press - 2.5 * s.pulse;
    bookmark(
        p,
        rect(x - half, s.y + 4., 2. * half, height),
        4. + 1.5 * s.press,
        drift,
    );
}
