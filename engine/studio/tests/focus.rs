use forma_engine::Action;
use forma_studio::{focus::*, id, Studio};
fn tap(s: &mut Studio, id: u32) {
    let r = s.ui.hit(id).unwrap().rect;
    for phase in [1, 2] {
        s.pointer(phase, r.cx(), r.cy())
    }
    s.render(0.016);
}
#[test]
fn countdown_survives_navigation_and_interrupted_sweeps() {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_library(12);
    s.resize(990., 1.);
    s.render(2.);
    tap(&mut s, id::FOCUS);
    assert!(s.focus.visible);
    s.focus.sync(20.);
    tap(&mut s, START);
    for (frame, id) in [73, 74, 72, 74].into_iter().enumerate() {
        s.focus.sync(20. + frame as f64 / 20.);
        tap(&mut s, id)
    }
    s.focus.sync(30.25);
    tap(&mut s, START);
    assert_eq!(s.ui.hit(START).unwrap().label, "Resume");
    s.focus.sync(35.);
    assert_eq!(s.focus.timer.seconds_left(), 1490);
    tap(&mut s, START);
    tap(&mut s, id::HOME);
    assert_eq!(s.components.library.section, 12);
    s.focus.sync(55.);
    tap(&mut s, id::FOCUS);
    assert_eq!(s.focus.timer.seconds_left(), 1470);
    s.focus.sync(1524.75);
    s.render(0.01);
    assert_eq!(s.ui.hit(START).unwrap().label, "Again");
    assert_eq!(s.timeout(), 0.);
    tap(&mut s, START);
    assert!(s.focus.timer.running());
    tap(&mut s, RESET_TIMER);
    assert!(!s.focus.timer.running());
    assert_eq!(s.focus.timer.seconds_left(), 1500);
}
#[test]
fn reduced_motion_and_dark_light_layouts() {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.set_os_reduce(true);
    s.show_focus();
    for (width, scale) in [(300., 1.), (390., 2.), (850., 1.25), (1280., 1.)] {
        s.resize(width, scale);
        s.apply(Action::Activate(id::THEME));
        assert!(!s.render(0.016));
        for h in &s.ui.hits {
            assert!(
                h.rect.x >= 0. && h.rect.right() <= width && h.rect.bottom() <= s.layout.height
            );
        }
        let slider = s.ui.hit(MINUTES).unwrap().rect;
        s.pointer(1, slider.x, slider.cy());
        s.pointer(2, slider.x, slider.cy());
        assert_eq!(s.focus.timer.duration(), 60);
        tap(&mut s, DIAL);
        assert!(!s.render(0.016));
        tap(&mut s, START);
        s.focus.sync(10000. + width as f64);
        assert!(!s.render(0.016));
        tap(&mut s, RESET_TIMER);
    }
}
#[test]
fn short_timer_sleeps_between_seconds() {
    let mut s = Studio::default();
    s.show_focus();
    s.resize(390., 1.);
    s.apply(Action::Set(MINUTES, 1.));
    s.render(0.016);
    tap(&mut s, START);
    for i in 1..=174 {
        s.focus.sync(i as f64 / 60.);
        let busy = s.render(1. / 60.);
        if i == 174 {
            assert!(!busy);
            assert!((s.timeout() - 0.1).abs() < 0.001)
        }
    }
    s.apply(Action::Set(MINUTES, 12.));
    assert_eq!(s.focus.timer.seconds_left(), 720);
    assert!(!s.focus.timer.running());
}
#[test]
fn short_and_tall_hosts_keep_the_timer_in_view() {
    let mut s = Studio::default();
    s.show_focus();
    for (w, h) in [
        (375., 667.),
        (639., 1309.),
        (1280., 1440.),
        (850., 614.),
        (390., 984.),
    ] {
        s.resize_viewport(w, h, 1.);
        s.render(0.016);
        assert_eq!(s.layout.height, h);
        let first = s.ui.hit(DIAL).unwrap().rect;
        let last = s.ui.hit(START).unwrap().rect;
        assert!(first.y > 68. && last.bottom() < h);
        assert!(((first.y + last.bottom()) / 2. - h / 2.).abs() < 90.);
    }
}
