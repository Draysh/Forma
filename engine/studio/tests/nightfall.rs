use forma_engine::{Action::*, ControlState, Role};
use forma_studio::{nightfall::*, Studio};
fn setup() -> Studio {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_nightfall();
    s.resize_viewport(1080., 710., 1.);
    assert!(!s.render(3.));
    s
}
fn intensity(s: &Studio, id: u32) -> f32 {
    let Role::Slider { value, .. } = s.ui.hit(id).unwrap().role else {
        panic!()
    };
    value
}
#[test]
fn change_save_revert_reset_and_escape() {
    let mut s = setup();
    assert_eq!(s.ui.hit(SAVE).unwrap().state, ControlState::Disabled);
    s.apply(Set(LEVEL, 33.));
    assert!(s.render(0.01));
    assert!(s.scene_shortcut('S', false));
    s.apply(Set(LEVEL, 14.));
    s.apply(Activate(REVERT));
    s.render(3.);
    assert_eq!(intensity(&s, LEVEL), 33.);
    s.apply(Activate(RESET));
    s.render(3.);
    assert_eq!(s.ui.hits.len(), 2);
    assert_eq!(s.ui.focus, Some(CANCEL));
    s.ui.tab(true);
    assert_eq!(s.ui.focus, Some(CONFIRM));
    s.cancel();
    assert_eq!(s.ui.focus, Some(RESET));
    s.render(3.);
    assert_eq!(intensity(&s, LEVEL), 33.);
    s.apply(Activate(RESET));
    s.render(3.);
    s.apply(Activate(CONFIRM));
    s.render(3.);
    assert_eq!(intensity(&s, LEVEL), 96.);
    s.apply(Activate(REVERT));
    s.show_library(0);
    assert!(!s.nightfall.visible);
    s.show_nightfall();
    s.render(3.);
    assert_eq!(intensity(&s, LEVEL), 33.);
}
#[test]
fn scroll_reverse_hidden_focus_and_disabled_controls() {
    let mut s = setup();
    let r = s.nightfall.list.bounds;
    assert!(s.nightfall.list.limit() > 0.);
    assert_eq!(s.scroll_layers(r.cx(), r.cy(), 80.), 0.);
    assert!(s.render(0.05));
    assert!(s.nightfall.list.offset() > 0.);
    s.scroll_layers(r.cx(), r.cy(), -90.);
    s.render(3.);
    assert_eq!(s.nightfall.list.offset(), 0.);
    s.ui.focus = Some(LEVEL + 6);
    s.render(3.);
    assert!(s.ui.hit(LEVEL + 6).unwrap().rect.h > 30.);
    s.apply(Set(LEVEL + 5, 95.));
    assert_eq!(intensity(&s, LEVEL + 5), 35.);
    s.set_os_reduce(true);
    s.apply(Activate(SWITCH + 5));
    assert!(!s.render(0.01));
    assert!(s.ui.hit(LEVEL + 5).unwrap().state.enabled());
    s.apply(Activate(SCENE));
    assert!(!s.render(0.01));
}
#[test]
fn phone_density_and_desktop_layout() {
    let mut s = setup();
    for (w, h) in [
        (300., 650.),
        (390., 844.),
        (639., 1309.),
        (830., 600.),
        (900., 600.),
        (1280., 800.),
    ] {
        s.resize_viewport(w, h, 1.25);
        for id in DENSITY..DENSITY + 3 {
            s.apply(Activate(id));
            s.render(3.);
            let area = s.nightfall.list.bounds;
            assert!(s.ui.hit(RESET).unwrap().rect.bottom() <= s.layout.height);
            for hit in &s.ui.hits {
                assert!(
                    hit.rect.x >= 0. && hit.rect.right() <= w + 0.001,
                    "{w} {hit:?}"
                );
            }
            if s.layout.mobile {
                assert_eq!(s.nightfall.list.limit(), 0.);
                assert!(area.bottom() <= s.layout.height);
                assert!(s.ui.hit(LEVEL + 6).unwrap().rect.h > 32.);
            }
        }
    }
}
#[test]
fn saved_snapshot_is_atomic_and_keeps_muted_levels() {
    let mut s = setup();
    let before = s.nightfall.snapshot();
    s.apply(Set(LEVEL, 13.));
    s.apply(Activate(SWITCH));
    assert_eq!(s.nightfall.snapshot(), before);
    s.apply(Activate(SAVE));
    let saved = s.nightfall.snapshot();
    assert_ne!(saved, before);
    assert!(!s.nightfall.restore(0xff));
    assert_eq!(s.nightfall.snapshot(), saved);
    assert!(s.nightfall.restore(before));
    assert!(s.nightfall.restore(saved));
    s.render(3.);
    assert_eq!(intensity(&s, LEVEL), 13.);
    assert_eq!(s.ui.hit(LEVEL).unwrap().state, ControlState::Disabled);
}
