use forma_engine::{rect, Canvas, Controls, Fonts, Item, Role, Signal, Surface, SETTINGS_ICON};

#[test]
fn shell_controls_keep_fixed_targets_and_rest_after_selection() {
    let fonts = Fonts::default();
    let mut image = Surface::new(300, 152).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        scale: 1.,
        fonts: &fonts,
    };
    let row = rect(10., 10., 182., 42.);
    for reduced in [false, true] {
        let mut ui = Controls::default();
        ui.reduced = reduced;
        for i in 0..90 {
            ui.begin(1. / 60.);
            let active = i > 0;
            ui.navigation_row(
                &mut p,
                1,
                row,
                Item::new("All recorded clips", SETTINGS_ICON),
                active,
                Some(4096),
            );
            ui.signal_face(
                &mut p,
                2,
                rect(10., 62., 150., 28.),
                if active {
                    Signal::Warning
                } else {
                    Signal::Active
                },
            );
            ui.segment_face(
                &mut p,
                3,
                rect(10., 100., 270., 36.),
                if active {
                    rect(110., 102., 168., 32.)
                } else {
                    rect(12., 102., 98., 32.)
                },
            );
            ui.finish(&mut p);
            assert_eq!(ui.hits.len(), 1);
            let hit = ui.hit(1).unwrap();
            assert_eq!(hit.role, Role::Choice(active));
            assert_eq!(hit.label, "All recorded clips");
            assert_eq!(ui.description(1), Some("4096"));
            assert_eq!(
                (hit.rect.x, hit.rect.y, hit.rect.w, hit.rect.h),
                (row.x, row.y, row.w, row.h)
            );
            if reduced || i > 80 {
                assert!(!ui.moving)
            } else if i == 1 {
                assert!(ui.moving)
            }
        }
    }
}
