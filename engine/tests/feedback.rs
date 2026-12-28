use forma_engine::{rect, Canvas, Controls, Feedback, Fonts, Surface, Toast};

#[test]
fn feedback_marks_settle_and_reduced_motion_draws_the_same_final_pixels() {
    let fonts = Fonts::default();
    for cue in [
        Feedback::Undo,
        Feedback::Success,
        Feedback::Notice,
        Feedback::Question,
        Feedback::Warning,
    ] {
        let render = |age, reduced| {
            let mut ui = Controls::default();
            ui.reduced = reduced;
            let mut image = Surface::new(64, 64).unwrap();
            let mut p = Canvas {
                pixels: &mut image,
                scale: 2.,
                fonts: &fonts,
            };
            ui.begin(0.01);
            ui.feedback_mark(&mut p, rect(0., 0., 32., 32.), cue, age);
            ui.finish(&mut p);
            (image, ui.moving)
        };
        let (early, moving) = render(0.22, false);
        let (end, idle) = render(0.55, false);
        let (still, anim) = render(0., true);
        assert!(moving && !idle && !anim);
        assert_eq!(end.data(), still.data());
        if cue != Feedback::Warning {
            assert_ne!(early.data(), end.data());
        }
    }
}
#[test]
fn undo_target_expires_and_progress_handles_an_interrupted_job() {
    let mut ui = Controls::default();
    let mut image = Surface::new(320, 120).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        scale: 1.,
        fonts: &Fonts::default(),
    };
    let mut toast = Toast::default();
    let full = "Four clips returned to your library";
    toast.show(full, Some((4, "Undo")));
    for (dt, v, active) in [
        (0.01, 0., true),
        (0.1, 0.8, true),
        (4., 1., true),
        (3., 0., false),
    ] {
        ui.begin(dt);
        toast.paint(&mut ui, &mut p, rect(0., 0., 300., 120.), dt);
        ui.task_progress(&mut p, 1, rect(12., 8., 270., 7.), v);
        ui.finish(&mut p);
        assert_eq!(ui.hit(4).is_some(), active);
        if active {
            assert_eq!(ui.description(4), Some(full));
        }
    }
}
