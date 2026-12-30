use super::*;
use FontStyle::{Body, Label};

/// The page header is deliberately flat except for one optical surface
/// shared by search, appearance and accent. Navigation remains in flow.
pub(crate) fn header(
    p: &mut Canvas,
    ui: &mut Controls,
    l: Layout,
    library: bool,
    keyboard: bool,
    browsing: bool,
) {
    let t = ui.theme;
    let x = l.left;
    let end = x + l.inner;
    let y = if l.inner < 540. { 41. } else { 51. };
    let compact = l.inner < 396.;
    let dock = if compact { 123. } else { 148. };
    let brand = rect(x, y - 21., if compact { 31. } else { 133. }, 42.);
    crate::view::mark(p, x, y - 11., 22., t);
    ui.register(HOME, brand, "Library home", Role::Button);
    if !compact {
        p.text("Moonrise", x + 36., y, 21., Label, t.ink);
    }
    let link = rect(
        brand.right() + if compact { 4. } else { 12. },
        y - 22.,
        89.,
        44.,
    );
    let id = if library {
        library::BROWSE
    } else if keyboard {
        PANEL
    } else {
        COMPONENTS
    };
    ui.register(
        id,
        link,
        if library {
            "Browse sections"
        } else {
            "Component library"
        },
        Role::Button,
    );
    let c = mix(t.ink, t.accent, ui.hover_amount(id));
    p.text("Library", link.x + 3., y, 16., Label, c);
    if library {
        let v = ui.animate(id, 29, if browsing { -1. } else { 1. }, ui.feel.glide) * 2.;
        let left = link.x + 64.;
        p.line(
            &[(left, y - v), (left + 4.5, y + v), (left + 9., y - v)],
            1.6,
            c,
        );
    }
    if !library && compact {
        p.glyph(Glyph::Right, link.x + 70., y, 14., c);
    }
    if l.inner >= 650. {
        let b = rect(x + 252., y - 22., 113., 44.);
        if library || keyboard {
            let action = if library { library::EDITOR } else { EXPLORE };
            ui.register(action, b, "Preset editor", Role::Button);
            let hue = mix(t.secondary, t.ink, ui.hover_amount(action));
            p.text("Preset editor", b.x, y, 16., Body, hue);
        }
        if !keyboard {
            let b = b.shift(if library { 126. } else { 0. }, 0.);
            ui.register(PANEL, b, "Keyboard", Role::Button);
            let hue = mix(t.secondary, t.ink, ui.hover_amount(PANEL));
            p.text("Keyboard", b.x, y, 16., Body, hue);
        }
    }
    let tray = rect(end - dock, y - 21., dock, 42.);
    let ids = [commands::OPEN, THEME, COLOR];
    let hover = ids.map(|id| ui.hover_amount(id));
    let down = ids.map(|id| {
        ui.animate(
            id,
            24,
            u8::from(ui.pressed(id)) as f32,
            Spring::new(610., 35.),
        )
    });
    // A soft ink wash groups the tools. Only the tool under contact
    // picks up the glass, leaving the other two on the same flat plane.
    p.round(tray, 21., mix(t.paper, t.ink, 0.065));
    for (i, id) in ids.into_iter().enumerate() {
        let w = (dock - 7.) / 3.;
        let b = rect(tray.x + 3.5 + w * i as f32, tray.y, w, tray.h);
        let role = if id == THEME {
            Role::Toggle(!t.dark())
        } else {
            Role::Button
        };
        ui.register(
            id,
            b,
            ["Open commands", "Light theme", "Accent color"][i],
            role,
        );
        let cx = b.cx();
        let cy = y + 1.5 * down[i];
        let h = hover[i];
        let contact = down[i].clamp(0., 1.);
        let face = rect(cx - 16., cy - 16., 32., 32.).inset(-1.6 * h + contact);
        if h > 0.015 || contact > 0.015 {
            p.round(
                face,
                face.h * 0.5,
                mix(t.paper, t.ink, 0.065 + 0.082 * h + 0.05 * contact),
            );
        }
        if contact > 0.035 && t.glass {
            moonrise_contact(p, face, face.h * 0.5, t, contact, 0.16);
        }
        if id == COLOR {
            p.round(
                rect(cx - 7., cy - 7., 14., 14.).inset(-h + down[i]),
                4.5,
                t.accent,
            );
        } else {
            let icon = if i == 0 {
                Glyph::Search
            } else if t.dark() {
                Glyph::Sun
            } else {
                Glyph::Moon
            };
            ui.animated_glyph(p, id, icon, cx, cy, 18. - down[i] * 2., t.ink);
        }
    }
}
