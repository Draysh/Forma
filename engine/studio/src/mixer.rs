//! A small application binding. The two hosts choose their own volume ranges.
use super::*;
pub const LEVEL: Id = 60;
pub const COPY_LEVEL: Id = 62;
pub const RESTORE_LEVEL: Id = 63;
pub fn initial(max: u16) -> Volume {
    Volume::new(
        max.max(1).try_into().unwrap(),
        (max as f32 * 0.68).round() as u16,
    )
}
pub fn paint(
    ui: &mut Controls,
    p: &mut Canvas,
    l: Layout,
    volume: Volume,
    notice: Option<(Id, bool, f32)>,
) {
    use FontStyle::*;
    let t = ui.theme;
    let (x, w) = (l.left, l.inner);
    p.text("Volume", x, 114., 36., Display, t.ink);
    let status = if volume.muted {
        "Muted".into()
    } else {
        format!("{} / {}", volume.level(), volume.maximum())
    };
    p.text(
        &status,
        x + w - p.width(&status, 19., Label),
        114.,
        19.,
        Label,
        if volume.muted { t.secondary } else { t.accent },
    );
    // Each pair of pixel columns follows the next one toward the center.
    // The tiny creature at the crest falls asleep as the sound fades.
    let center = x + w * 0.5;
    let count = ((w - 52.) / 14.).floor() as usize;
    let intensity = volume.output() as f32 / volume.maximum() as f32;
    let mut height = 0_f32;
    for i in 0..count {
        let u = i as f32 / count as f32;
        let level = ui
            .animate(
                LEVEL,
                100 + i as u8,
                intensity,
                Spring::new(610. - 470. * u, 26. - 12. * u),
            )
            .clamp(0., 1.1);
        let envelope = 0.46 + 0.38 * (u * 11.).cos() + 0.16 * (u * 26.).sin();
        let n = (level * (0.3 + envelope) * (1. - u * 0.55) * 7.).round() as i32;
        height = height.max(n as f32);
        let c = mix(t.rail, t.accent, level.min(0.5) * 2. * (1. - 0.5 * u));
        for sign in [-1., 1.] {
            for j in -n..=n {
                p.pixel(
                    center + sign * (25. + 7. * i as f32),
                    207. + j as f32 * 6.,
                    4.,
                    c,
                );
            }
        }
    }
    let y = 207. - (height * 1.35).round();
    let awake = ui.animate(
        LEVEL,
        99,
        if intensity > 0. { 1. } else { 0. },
        ui.feel.latch,
    );
    let face = if awake > 0.42 {
        [
            0x038, 0x07c, 0x0fe, 0x1ff, 0x1bb, 0x1bb, 0x1ff, 0x1ff, 0x155,
        ]
    } else {
        [
            0x000, 0x000, 0x038, 0x07c, 0x0fe, 0x1ff, 0x139, 0x1ff, 0x0fe,
        ]
    };
    p.glyph(
        Glyph::Custom(face),
        center,
        y,
        36.,
        mix(t.secondary, t.ink, awake),
    );
    ui.volume(p, LEVEL, rect(x, 271., w, 104.), volume);
    let a = rect(x, 420., w * 0.36, 48.);
    ui.action_button(
        p,
        RESTORE_LEVEL,
        a,
        Item::new(
            "Reset",
            Glyph::Custom([0x03c, 0x142, 0x181, 0x1c1, 0x001, 0x001, 0x082, 0x07c, 0]),
        ),
        false,
        None,
    );
    let (label, icon) = match notice {
        Some((COPY_LEVEL, true, _)) => ("Copied", Glyph::Done),
        Some((COPY_LEVEL, false, age)) if age > 0. => ("Copy failed", Glyph::Copy),
        _ => ("Copy setting", Glyph::Copy),
    };
    ui.action_button(
        p,
        COPY_LEVEL,
        rect(a.right() + 12., 420., w - a.w - 12., 48.),
        Item::new(label, icon),
        true,
        None,
    );
}
