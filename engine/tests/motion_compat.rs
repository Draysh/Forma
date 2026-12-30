use forma_engine::{rect, Canvas, Controls, Fonts, Glyph, Role, Surface, Theme};

#[test]
fn hover_delay_is_local_and_short_crossings_cancel() {
    let fonts = Fonts::default();
    let mut surface = Surface::new(40, 40).unwrap();
    let mut p = Canvas {
        pixels: &mut surface,
        fonts: &fonts,
        scale: 1.,
    };
    // Leaving cancels a pending gesture. A gesture that has already started
    // finishes once, even after the pointer has crossed the next button.
    let mut crosses = |ui: &mut Controls, seconds: f32| {
        for (dt, x) in [(0., -1.), (0., 20.), (seconds, 20.), (0., -1.)] {
            ui.pointer(0, x, 20.);
            ui.begin(dt);
            ui.register(1, rect(0., 0., 40., 40.), "Cut", Role::Button);
            ui.animated_glyph(&mut p, 1, Glyph::Scissors, 20., 20., 18., 0xffffff);
            ui.finish(&mut p);
        }
        ui.moving
    };
    let mut quick = Controls::default();
    quick.set_icon_dwell(0.052);
    assert!(!crosses(&mut quick, 0.051));
    assert!(crosses(&mut quick, 0.053));

    let mut standard = Controls::default();
    assert!(!crosses(&mut standard, 0.084));
    assert!(crosses(&mut standard, 0.086));

    quick.reduced = true;
    assert!(!crosses(&mut quick, 0.10));
    quick.reduced = false;
    quick.set_icon_dwell(f32::NAN);
    assert!(!crosses(&mut quick, 0.060));
    quick.set_icon_dwell(0.);
    assert!(crosses(&mut quick, 0.));
}

#[test]
fn releasing_a_checkbox_clears_the_short_stroke_before_the_spring_stops() {
    let fonts = Fonts::default();
    for light in [false, true] {
        let mut ui = Controls::default();
        ui.theme = Theme::new(light, 0xb0aaff);
        let mut draw = |dt, on| {
            let mut surface = Surface::new(40, 40).unwrap();
            let mut p = Canvas {
                pixels: &mut surface,
                fonts: &fonts,
                scale: 1.,
            };
            ui.begin(dt);
            ui.checkbox(&mut p, 1, rect(8., 0., 32., 40.), "", on);
            ui.finish(&mut p);
            // The stroke starts five pixels to the left of the center.
            let center = surface.pixels()[20 * 40 + 20];
            let has_ink =
                (18..23).any(|y| (13..18).any(|x| surface.pixels()[y * 40 + x] != center));
            (has_ink, ui.moving)
        };
        assert_eq!(draw(0., true), (true, false));
        assert_eq!(draw(0.120, false), (false, true));
        assert_eq!(draw(1., false), (false, false));
    }
}
