//! A single length of fabric. The fold stays at the requested value while
//! its shoulders stretch behind the hand and then recover.
use super::*;

fn tension(s: Pose) -> f32 {
    let lag = ((s.f - s.follow) * s.w / 30.).clamp(-1., 1.);
    s.velocity * 0.6 + lag * 0.4
}

pub(super) fn slider(p: &mut Canvas, s: Pose) {
    let x = s.x + s.f * s.w;
    let drag = tension(s);
    let lift = 4. + 4.5 * s.press + drag.abs() * 2.;
    let thickness = 6. + 1.8 * s.press;
    let top = s.y - lift - thickness;
    let bottom = s.y - lift + thickness;
    let radius = 2_f32;

    // Taper the end cap as the fold meets either endpoint.
    for (side, end, color) in [(-1., s.x, ACCENT), (1., s.x + s.w, mix(RAIL, BAR, 0.35))] {
        let distance = (end - x).abs();
        if distance <= 0.5 {
            continue;
        }
        let radius = radius.min(distance * 0.3);
        let run = distance - radius;
        let reach = (30. + 8. * s.press - side * drag * 17.).min(run);
        let u = |t: f32| x + side * reach * t;
        let tip = x + side * run;
        let mut path = PathBuilder::new();
        path.move_to(x, top);
        path.cubic_to(u(0.38), top, u(0.48), s.y - radius, u(1.), s.y - radius);
        path.line_to(tip, s.y - radius);
        path.cubic_to(
            tip + side * radius * 1.333,
            s.y - radius,
            tip + side * radius * 1.333,
            s.y + radius,
            tip,
            s.y + radius,
        );
        path.line_to(u(1.), s.y + radius);
        path.cubic_to(u(0.48), s.y + radius, u(0.38), bottom, x, bottom);
        fill(p, path, color);
    }

    // A slim ivory seam is the read point even as the cloth changes shape.
    let seam = 3.4 + 0.8 * s.press;
    p.round(
        rect(x - seam / 2., top - 1., seam, bottom - top + 2.),
        seam * 0.5,
        INK,
    );
}

pub(super) fn histogram(p: &mut Canvas, s: Pose) {
    let pitch = s.w / (DATA.len() - 1) as f32;
    let width = (pitch * 0.67).min(14.);
    for (i, &v) in DATA.iter().enumerate() {
        let h = 68. * v;
        let x = s.x + pitch * i as f32;
        p.round(
            rect(x - width * 0.5, s.y - h, width, h),
            3.5,
            if i == s.bin { ACCENT } else { BAR },
        );
    }

    // Only the fabric below the bars flexes. Its crest lands immediately
    // beneath the selected bin, with the loose end trailing the gesture.
    // Let the fold flow through each step while the selected bar itself
    // stays locked to the actual bin. Never drift as far as a neighboring center.
    let lag = ((s.follow - s.f) * s.w).clamp(-pitch * 0.68, pitch * 0.68);
    let x = s.x + (pitch * s.bin as f32 + lag).clamp(0., s.w);
    let drag = tension(s);
    let y = s.y + 13. + 1.5 * s.pulse;
    let top = s.y + 6. - 1.5 * s.press;
    let mut path = PathBuilder::new();
    path.move_to(x, top);
    for side in [1., -1.] {
        let room = if side > 0. { s.x + s.w - x } else { x - s.x };
        let span = (width * 0.7 + s.press * 1.5 - drag * side * 6.).min(room + 10.);
        let u = |t: f32| x + side * span * t;
        if side > 0. {
            path.cubic_to(u(0.45), top, u(0.55), y, u(1.), y);
            path.cubic_to(u(0.5), y + 1., u(0.36), top + 5., x, top + 5.);
        } else {
            path.cubic_to(u(0.36), top + 5., u(0.5), y + 1., u(1.), y);
            path.cubic_to(u(0.55), y, u(0.45), top, x, top);
        }
    }
    fill(p, path, INK);
}
