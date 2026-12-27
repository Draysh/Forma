use forma_engine::{Action, Role};
use forma_studio::{id, quiet::*, Studio};
fn setup() -> Studio {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_quiet();
    s.resize(1080., 1.);
    s.render(2.);
    s
}
fn value(s: &Studio, id: u32) -> u8 {
    let Role::Wheel { value, .. } = s.ui.hit(id).unwrap().role else {
        panic!()
    };
    value
}
#[test]
fn gestures_preserve_minutes_capture_and_settle() {
    let mut s = setup();
    let r = s.ui.hit(FROM).unwrap().rect;
    for phase in [1, 2] {
        s.pointer(phase, r.cx(), r.cy() + r.h / 3.)
    }
    s.render(0.01);
    assert_eq!(value(&s, FROM), 23);
    s.pointer(1, r.cx(), r.cy());
    s.pointer(0, r.cx(), r.cy() - r.h * 0.68);
    s.render(0.02);
    assert_eq!(value(&s, FROM), 1);
    s.pointer(0, r.cx(), r.cy() - r.h / 3.);
    s.pointer(2, r.cx(), r.cy() - r.h / 3.);
    assert!(s.render(0.01));
    assert_eq!(value(&s, FROM), 0);
    assert_eq!(value(&s, FROM + 1), 30);
    assert!(!s.render(2.));
    assert_eq!(s.quiet.duration(), 390);
    assert!(s.ui.scroll_wheel(FROM, 0.6).is_none());
    for v in [0.6, 1., 1.] {
        let a = s.ui.scroll_wheel(FROM, v).unwrap();
        s.apply(a);
    }
    s.render(1.);
    assert_eq!(value(&s, FROM), 3);
}
#[test]
fn keyboard_pairs_expire_and_columns_wrap() {
    let mut s = setup();
    let r = s.ui.hit(UNTIL + 1).unwrap().rect;
    for phase in [1, 2] {
        s.pointer(phase, r.cx(), r.cy())
    }
    assert_eq!(s.ui.focus, Some(UNTIL + 1));
    s.apply(s.ui.step(UNTIL + 1, -1).unwrap());
    assert_eq!(value(&s, UNTIL + 1), 59);
    for (digit, now, answer) in [(4, 0., 4), (8, 0.2, 48), (1, 0.3, 1), (3, 2., 3)] {
        let a = s.ui.wheel_digit(digit, now).unwrap();
        s.apply(a);
        assert_eq!(value(&s, UNTIL + 1), answer);
    }
    s.ui.tab(true);
    assert_eq!(s.ui.focus, Some(UNTIL));
    s.apply(s.ui.step(UNTIL, 100000).unwrap());
    s.apply(s.ui.step(UNTIL, 1).unwrap());
    assert_eq!(value(&s, UNTIL), 0);
}
#[test]
fn both_instances_survive_rapid_reversals_and_catalog_navigation() {
    let mut s = setup();
    for (width, scale) in [
        (300., 2.),
        (390., 1.),
        (639., 1.5),
        (770., 1.25),
        (1280., 1.),
    ] {
        s.resize(width, scale);
        s.render(2.);
        let r = s.ui.hit(FROM + 2).unwrap().rect;
        for expected in [10, 22] {
            for phase in [1, 2] {
                s.pointer(phase, r.cx(), r.cy())
            }
            assert!(s.render(0.04));
            assert_eq!(value(&s, FROM), expected);
            assert_eq!(value(&s, UNTIL), 7);
        }
        assert!(s
            .ui
            .hits
            .iter()
            .all(|h| h.rect.right() <= width + 0.01 && h.rect.bottom() <= s.layout.height));
        assert!(!s.render(2.));
    }
    s.apply(Action::Activate(id::HOME));
    s.render(1.);
    assert_eq!(s.components.library.section, 4);
    assert_eq!(value(&s, 3700), 9);
    s.apply(Action::Activate(3702));
    s.render(1.);
    assert_eq!(value(&s, 3700), 21);
    s.apply(Action::Activate(id::QUIET));
    s.render(1.);
    assert_eq!(value(&s, FROM), 22);
}
#[test]
fn reduced_motion_export_and_equal_endpoints() {
    let mut s = setup();
    s.set_os_reduce(true);
    s.apply(Action::Activate(DAYS + 5));
    s.apply(Action::Activate(EXPORT));
    let text = s.copy.take().unwrap();
    assert!(text.contains("Saturday") && !text.contains("Sunday"));
    assert!(text.contains("510"));
    s.apply(Action::Set(UNTIL, 22.));
    s.apply(Action::Set(UNTIL + 1, 30.));
    assert_eq!(s.quiet.duration(), 1440);
    assert!(!s.render(0.01));
    s.apply(Action::Activate(RESTORE));
    assert!(!s.render(0.01));
    assert_eq!(s.quiet.duration(), 510);
}
