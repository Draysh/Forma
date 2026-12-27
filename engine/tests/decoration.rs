use forma_engine::{rect, rgb, Canvas, Controls, Fonts, Glyph, Role, Surface};

fn frame(ui: &mut Controls, fonts: &Fonts, illustrated: bool, on: bool, dt: f32) -> Surface {
    let mut image = Surface::new(280, 120).unwrap();
    image.fill(rgb(ui.theme.paper));
    let mut p = Canvas {
        pixels: &mut image,
        fonts,
        scale: 1.,
    };
    ui.begin(dt);
    let switch = rect(10., 10., 260., 44.);
    let rail = rect(10., 65., 260., 44.);
    let value = if on { 68. } else { 23. };
    if illustrated {
        ui.toggle_with_icon(&mut p, 1, switch, "Audio", on, Some(Glyph::Cat));
        ui.comet_slider(&mut p, 2, rail, "Volume", (0., 100.), value);
    } else {
        ui.toggle(&mut p, 1, switch, "Audio", on);
        ui.linked_slider(&mut p, 2, rail, "Volume", (0., 100.), value);
    }
    ui.finish(&mut p);
    image
}

#[test]
fn artwork_is_local_and_transient_effects_leave_no_trace() {
    let mut ui = Controls::default();
    let fonts = Fonts::default();
    let plain = frame(&mut ui, &fonts, false, true, 0.);
    assert!(!ui.moving);
    let special = frame(&mut ui, &fonts, true, true, 0.);
    let split = 60 * 280 * 4;
    assert!(plain.data()[..split] != special.data()[..split]);
    assert!(plain.data()[split..] != special.data()[split..]);
    for (art, expected) in [(true, special), (false, plain)] {
        assert!(frame(&mut ui, &fonts, art, true, 0.).data() == expected.data());
        frame(&mut ui, &fonts, art, false, 1.0);
        let moving = frame(&mut ui, &fonts, art, true, 0.06);
        assert!(ui.moving && moving.data() != expected.data());
        assert_eq!(ui.hit(1).unwrap().role, Role::Toggle(true));
        assert!(matches!(
            ui.hit(2).unwrap().role,
            Role::Slider { value: 68., .. }
        ));
        let settled = frame(&mut ui, &fonts, art, true, 1.0);
        assert!(!ui.moving && settled.data() == expected.data());
        frame(&mut ui, &fonts, art, false, 0.05);
        ui.reduced = true;
        let reduced = frame(&mut ui, &fonts, art, true, 0.01);
        assert!(!ui.moving && reduced.data() == expected.data());
        ui.reduced = false;
    }
}

#[test]
fn text_edits_respect_character_boundaries_selection_and_limit() {
    use forma_engine::TextField;
    let mut f = TextField::new("été", 5);
    f.jump(-1, true);
    assert_eq!(f.selected(), "é");
    f.replace("ude!");
    assert_eq!(f.value(), "étude");
    f.select(1, 4);
    f.delete(false);
    assert_eq!(f.value(), "ée");
    f.delete(true);
    f.replace("A\nB");
    assert_eq!(f.value(), "ABe");
}

#[test]
fn mirrored_art_keeps_uniform_cells_at_fractional_scales() {
    use forma_engine::Kitten;
    let fonts = Fonts::default();
    for scale in [1_f32, 1.25, 1.5, 1.75, 2., 2.5] {
        let mut ui = Controls::default();
        let mut surface = Surface::new(520, 510).unwrap();
        let bounds = rect(31.3, 25.7, 124., 136.);
        let mut p = Canvas {
            pixels: &mut surface,
            scale,
            fonts: &fonts,
        };
        ui.begin(0.);
        Kitten::default().draw(&mut ui, &mut p, 1, bounds, "Pet");
        let u = (124. * scale / 38.).round() as usize;
        let left = (bounds.cx() * scale - 3.5 * u as f32).round() as usize;
        let floor = (bounds.bottom() * scale).round() as usize - 3 * u;
        // The entire face, including the ears and pupils, must mirror exactly.
        for y in floor - 25 * u..floor - 9 * u {
            let row = &p.pixels.pixels()[y * 520..(y + 1) * 520];
            for i in 0..10 * u {
                assert_eq!(
                    row[left - 1 - i],
                    row[left + u + i],
                    "scale={scale}, row={y}, offset={i}"
                );
            }
        }
        let eye = p.pixels.pixels()[(floor - 16 * u) * 520 + left + 4 * u];
        assert_eq!(eye.red(), (ui.theme.paper >> 16) as u8);
        // A mask with isolated marks must always create nine equal squares.
        let mask = Glyph::Custom([0x111, 0, 0, 0, 0x111, 0, 0, 0, 0x111]);
        p.pixels.fill(rgb(ui.theme.paper));
        p.glyph(mask, 66.4, 62.15, 18., ui.theme.ink);
        let full = p
            .pixels
            .pixels()
            .iter()
            .filter(|px| px.red() == (ui.theme.ink >> 16) as u8)
            .count();
        assert_eq!(full, 9 * ((scale * 2.).round() as usize).pow(2));
    }
}

#[test]
fn unchecked_box_keeps_empty_center_and_clear_space_on_hover() {
    let mut ui = Controls::default();
    let fonts = Fonts::default();
    let mut surface = Surface::new(220, 56).unwrap();
    let mut p = Canvas {
        pixels: &mut surface,
        scale: 1.,
        fonts: &fonts,
    };
    for phase in [0, 1, 2] {
        ui.pointer(phase, 20., 28.);
        ui.begin(0.18);
        p.pixels.fill(rgb(ui.theme.paper));
        ui.checkbox(&mut p, 1, rect(8., 6., 200., 44.), "Option", false);
        for y in 7..15 {
            for x in 7..33 {
                assert_eq!(
                    p.pixels.pixels()[y * 220 + x].red(),
                    (ui.theme.paper >> 16) as u8
                );
            }
        }
        for y in 23..33 {
            for x in 15..25 {
                assert_eq!(
                    p.pixels.pixels()[y * 220 + x],
                    p.pixels.pixels()[28 * 220 + 20]
                );
            }
        }
    }
}

#[test]
fn control_icons_move_as_whole_grids_at_fractional_scales() {
    use Glyph::*;
    let fonts = Fonts::default();
    let mut surface = Surface::new(120, 120).unwrap();
    let mut p = Canvas {
        pixels: &mut surface,
        scale: 1.,
        fonts: &fonts,
    };
    for icon in [
        Play,
        Pause,
        Stop,
        Copy,
        Pencil,
        Hash,
        Heart,
        HeartOutline,
        Done,
        Sine,
        Triangle,
        Square,
        Sunset,
        Moon,
        Sunrise,
        Feather,
        Bolt,
        Bounce,
        Star,
        Cat,
        Hills,
    ] {
        // Capture a one-pixel-per-cell baseline and compare every scaled cell.
        p.scale = 1.;
        p.pixels.fill(rgb(0));
        p.glyph(icon, 4.5, 4.5, 9., 0xffffff);
        let reference = p.pixels.clone();
        for scale in [1_f32, 1.25, 1.5, 1.75, 2., 2.5] {
            p.scale = scale;
            let unit = (2. * scale).round() as usize;
            for (cx, cy) in [(23.7, 24.3), (24., 21.1), (23.9, 25.8)] {
                p.pixels.fill(rgb(0));
                p.glyph(icon, cx, cy, 18., 0xffffff);
                let x = (cx * scale - 4.5 * unit as f32).round() as usize;
                let y = (cy * scale - 4.5 * unit as f32).round() as usize;
                for j in 0..9 * unit {
                    for i in 0..9 * unit {
                        assert_eq!(
                            p.pixels.pixels()[(y + j) * 120 + x + i],
                            reference.pixels()[j / unit * 120 + i / unit],
                            "{icon:?} at {scale}×"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn month_pages_cover_leap_years_and_monday_first_offsets() {
    use forma_engine::YearMonth;
    let june = YearMonth::new(2026, 6).unwrap();
    assert_eq!(june.first_weekday(), 0);
    assert_eq!(june.offset(7).label(), "January 2027");
    assert_eq!(june.offset(7).first_weekday(), 4);
    assert_eq!(YearMonth::new(2000, 2).unwrap().days(), 29);
    assert_eq!(YearMonth::new(1900, 2).unwrap().days(), 28);
    assert_eq!(YearMonth::new(2024, 2).unwrap().days(), 29);
    assert!(YearMonth::new(2024, 13).is_none());
}
