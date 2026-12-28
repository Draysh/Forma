use forma_engine::{rect, Canvas, Controls, Fonts, ScrollArea, Surface};

#[test]
fn large_scroll_offsets_reach_the_exact_target_and_stop_requesting_frames() {
    let mut image = Surface::new(80, 144).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        fonts: &Fonts::default(),
        scale: 1.,
    };
    let mut ui = Controls::default();
    for hz in [60, 144, 240] {
        let mut list = ScrollArea::default();
        list.seek_row(4000, 36.);
        let mut frame = |list: &mut ScrollArea| {
            ui.begin(1. / hz as f32);
            list.show_rows(
                &mut ui,
                &mut p,
                rect(0., 0., 80., 144.),
                4096,
                36.,
                |_, _, _, _| {},
            );
            ui.finish(&mut p);
            ui.moving
        };
        assert!(!frame(&mut list));
        for (delta, target) in [(180., 144_180.), (-540., 143_640.), (10_000., 147_312.)] {
            list.scroll(delta);
            assert!(frame(&mut list));
            let idle = (0..hz * 2).any(|_| !frame(&mut list));
            assert!(
                idle,
                "still moving at {} instead of {target} at {hz}Hz",
                list.offset()
            );
            assert_eq!(list.offset(), target);
            assert!(!frame(&mut list));
        }
    }
}
