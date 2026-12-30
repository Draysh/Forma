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
    if ui.couture() {
        p.couture_text(rect(x, 96., w - 122., 36.), "Volume", t.ink);
    } else {
        p.text("Volume", x, 114., 36., Display, t.ink);
    }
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
    // The mirrored level bars settle in sequence.
    let center = x + w * 0.5;
    let count = ((w - 52.) / 14.).floor() as usize;
    let intensity = volume.output() as f32 / volume.maximum() as f32;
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
        let height = 4. + level * (0.3 + envelope) * (1. - u * 0.55) * 84.;
        let c = mix(t.rail, t.accent, (level * 2.).min(1.) * (1. - 0.35 * u));
        for sign in [-1., 1.] {
            p.round(
                rect(
                    center + sign * (25. + 7. * i as f32) - 2.,
                    207. - height / 2.,
                    4.,
                    height,
                ),
                2.,
                c,
            );
        }
    }
    let glyph = if volume.muted || volume.level() == 0 {
        Glyph::Muted
    } else {
        Glyph::Speaker
    };
    ui.animated_glyph(
        p,
        LEVEL,
        glyph,
        center,
        207.,
        26.,
        if volume.muted { t.secondary } else { t.ink },
    );
    ui.volume(p, LEVEL, rect(x, 271., w, 104.), volume);
    let a = rect(x, 420., w * 0.36, 48.);
    ui.action_button(
        p,
        RESTORE_LEVEL,
        a,
        Item::new("Reset", Glyph::Reset),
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
