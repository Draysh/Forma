//! Treat the selected value as the photograph. Small, widely spaced
//! captions leave room for large italic type and a single hit of color.
use super::*;

const PAPER: Ink = 0x080708;
const IVORY: Ink = 0xfff6e8;
const QUIET: Ink = 0xb9b1ae;

fn caption(p: &mut Canvas, y: f32, name: &str) {
    let mut x = 28.;
    for c in name.chars() {
        x = p.text(&c.to_string(), x, y, 13., Label, IVORY) + 2.35;
    }
}

pub(super) fn draw(p: &mut Canvas, s: &State) {
    let red = s.accent;
    let press = |i: usize| if s.reduced { 0. } else { s.press[i] };
    let pulse = |i: usize| {
        if s.reduced {
            0.
        } else {
            s.pulse[i].clamp(0., 1.)
        }
    };
    caption(p, 48., "MOTION");
    for (i, name) in ["Soft", "Snap", "Bounce"].iter().enumerate() {
        let x = 28. + 344. * (i as f32 + 0.5) / 3.;
        if i == s.chosen {
            // The chosen word comes into focus, like a camera shutter.
            // No text moves through a neighboring word or input target.
            let energy = pulse(0);
            let h = [47., 47., 26.][i]
                * (1. - 0.085 * press(0) - 0.15 * energy.powi(6)
                    + 0.085 * (energy * PI).sin() * energy);
            let w = p.couture_width(name, h).min(111.);
            let y = 110. + if i < 2 { 5. } else { 0. };
            serif(
                p,
                rect(x - w * 0.5, y - h * 0.5, w, h),
                name,
                mix(red, IVORY, energy.powi(4)),
            );
        } else {
            let fade = (s.mode - i as f32).abs().min(1.);
            p.center(
                name,
                rect(x - 54., 90., 108., 40.),
                20.,
                Body,
                mix(IVORY, QUIET, fade),
            );
        }
    }

    caption(p, 207., "INTENSITY");
    let value = format!("{:.0}", 100. * s.amount);
    let h = 46. + 4. * press(1);
    let w = p.couture_width(&value, h);
    let color = mix(IVORY, red, press(1).max(pulse(1).powi(3)));
    serif(p, rect(344. - w, 230. - h, w, h), &value, color);
    serif(p, rect(350., 182., 22., 17.), "%", color);

    let x = 42. + 316. * s.amount;
    let rad = 10. + 3. * press(1) + 2. * pulse(1).powi(4);
    p.round(rect(42., 255.5, 316., 3.), 1.5, 0x423e40);
    p.round(rect(42., 255.5, x - 42., 3.), 1.5, IVORY);
    p.dot(x, 257., rad + 4., PAPER);
    p.dot(x, 257., rad, IVORY);
    if press(1) > 0.01 {
        p.dot(x, 257., rad * 0.49 * press(1), PAPER);
    }

    caption(p, 352., "MIRROR");
    let f = s.on.clamp(0., 1.);
    // Two fixed targets. The selected word stays legible while the
    // contrast moves to its new position.
    let turn = 4. * f * (1. - f);
    p.ring(rect(220., 328., 152., 48.), 0., 1., 0x635e5b);
    for (i, name) in ["Off", "On"].iter().enumerate() {
        let cell = rect(220. + 76. * i as f32, 328., 76., 48.);
        let active = (f >= 0.5) == (i == 1);
        if active {
            p.round(
                cell.inset(2. + press(2) + 2. * turn),
                0.,
                mix(IVORY, red, f),
            );
        }
        p.center(
            name,
            cell,
            18.,
            if active { Label } else { Body },
            if active { PAPER } else { QUIET },
        );
    }
    // Two full-bleed printing plates exchange places inside the button.
    // The title remains legible throughout the change of background.
    let inset = press(3) * 3.;
    let area = rect(28., 442., 344., 92.).inset(inset);
    let sweep = (1. - pulse(3)).powf(0.65);
    p.round(area, 0., IVORY);
    let start = (sweep * 1.9 - 0.9).max(0.);
    let end = (sweep * 1.9).min(1.);
    if end > start {
        p.round(
            rect(
                area.x + area.w * start,
                area.y,
                area.w * (end - start),
                area.h,
            ),
            0.,
            red,
        );
    }
    let complete = s.saved > 0.5;
    let (name, h) = if complete {
        ("Saved", 33.)
    } else {
        ("Save preset", 42.)
    };
    let height = h * (1. - 0.045 * press(3));
    serif(
        p,
        rect(
            49. + inset,
            area.cy() - height * 0.5 + if complete { 0. } else { 4. },
            233.,
            height,
        ),
        name,
        PAPER,
    );
    // The arrow folds into a check, sharing the far end of the shaft.
    let k = s.saved.clamp(0., 1.);
    let x = 328. + 4. * press(3);
    let y = area.cy();
    let a = (x - 14. + 1.5 * k, y);
    let b = (x + 14. - 18. * k, y + 9. * k);
    let c = (x + 4. + 9. * k, y - 10. + k);
    let d = (x + 4. + 4. * k, y + 10. - 10. * k);
    p.line(&[a, b, c], 3.2, PAPER);
    if k < 0.98 {
        p.line(
            &[
                b,
                (b.0 + (d.0 - b.0) * (1. - k), b.1 + (d.1 - b.1) * (1. - k)),
            ],
            3.2,
            PAPER,
        );
    }
}
