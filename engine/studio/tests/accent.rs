use forma_engine::{Action, Finish, Role};
use forma_studio::{accent::*, id, Studio};
fn setup() -> Studio {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_accent();
    s.resize_viewport(1080., 720., 1.);
    s.render(2.);
    s
}
fn type_in(s: &mut Studio, text: &str) {
    let f = s.components.field(HEX).unwrap();
    f.select(0, usize::MAX);
    f.replace(text);
}
#[test]
fn artwork_replays_the_selected_response_without_changing_ink() {
    let mut s = setup();
    s.preview(2);
    s.resize_viewport(390., 316., 1.);
    s.render(2.);
    let idle = s.image.clone();
    let ink = s.components.accent.picker.rgb();
    let frames = [Finish::Fluid, Finish::Balanced, Finish::Precise].map(|finish| {
        s.ui.finish_as(finish);
        s.components.accent.preview_response();
        assert!(s.render(0.13));
        let frame = s.image.clone();
        assert!(!s.render(2.));
        assert_eq!(s.components.accent.picker.rgb(), ink);
        assert!(s.image.data() == idle.data());
        frame
    });
    for (i, frame) in frames.iter().enumerate() {
        assert!(frames[..i].iter().all(|other| other.data() != frame.data()));
    }
    s.set_os_reduce(true);
    s.components.accent.preview_response();
    assert!(!s.render(0.13));
    assert!(s.image.data() == idle.data());
    s.set_os_reduce(false);
    s.set_design_choice(4, 0);
    s.components.accent.preview_response();
    assert!(!s.render(0.13));
    assert!(s.image.data() == idle.data());
}

#[test]
fn custom_value_survives_view_changes_and_theme_adjustment() {
    let mut s = setup();
    type_in(&mut s, "#001122");
    s.render(2.);
    assert_ne!(s.ui.theme.accent, 0x001122);
    s.apply(Action::Activate(EXPORT));
    assert_eq!(s.copy.take().as_deref(), Some("#001122"));
    s.apply(Action::Activate(id::THEME));
    s.render(2.);
    assert_eq!(s.ui.theme.accent, 0x001122);
    s.apply(Action::Activate(BROWSE));
    s.render(2.);
    assert!(s.ui.hit(CATALOG).is_some());
    assert_eq!(s.ui.theme.accent, 0x001122);
    s.apply(Action::Activate(CATALOG));
    s.render(2.);
    assert_eq!(s.components.field(HEX).unwrap().value(), "#001122");
    s.apply(Action::Activate(id::COLOR));
    s.render(2.);
    s.apply(Action::Activate(id::SWATCH + 1));
    s.render(2.);
    assert_eq!(s.ui.theme.accent, forma_engine::tokens::ACCENTS[1].2);
}
#[test]
fn invalid_edits_do_not_overwrite_or_copy() {
    let mut s = setup();
    type_in(&mut s, "#x");
    s.render(2.);
    assert!(s.ui.hit(EXPORT).is_none());
    s.apply(Action::Activate(EXPORT));
    assert!(s.copy.is_none());
    assert_eq!(s.ui.theme.accent, forma_engine::tokens::ACCENTS[0].1);
    type_in(&mut s, "#3df");
    s.submit_field(HEX);
    s.apply(Action::Activate(EXPORT));
    assert_eq!(s.copy.as_deref(), Some("#33DDFF"));
}
#[test]
fn press_slide_reversal_and_settling() {
    let mut s = setup();
    let a = s.ui.hit(SLIDERS).unwrap().rect;
    s.pointer(1, a.x + 13., a.cy());
    s.pointer(0, a.right(), a.cy());
    s.pointer(2, a.cx(), a.cy());
    assert!(s.render(0.01));
    assert_eq!(s.components.accent.picker.hsl()[0], 180.);
    for _ in 0..3 {
        s.apply(s.ui.step(SLIDERS, 1).unwrap())
    }
    assert_eq!(s.components.accent.picker.hsl()[0], 183.);
    assert!(!s.render(2.));
    let before = s.components.accent.picker.rgb();
    s.apply(Action::Activate(REMIX));
    assert_ne!(before, s.components.accent.picker.rgb());
    assert!(s.render(0.016));
    s.set_os_reduce(true);
    assert!(!s.render(0.016));
    s.apply(Action::Activate(REMIX));
    assert!(!s.render(0.016));
}
#[test]
fn header_and_commands_reach_the_mixer_at_each_breakpoint() {
    for w in [300., 390., 639., 799., 800., 1280.] {
        let mut s = Studio::default();
        s.show_library(4);
        s.resize_viewport(w, 720., 1.25);
        s.render(2.);
        s.apply(Action::Activate(id::COLOR));
        s.render(2.);
        let r = s.ui.hit(OPEN).unwrap().rect;
        for phase in [1, 2] {
            s.pointer(phase, r.cx(), r.cy())
        }
        s.render(2.);
        assert!(s.components.accent.visible);
        for (i, h) in s.ui.hits.iter().enumerate() {
            let r = h.rect;
            assert!(
                r.x >= 0. && r.right() <= w + 0.01 && r.y >= 0. && r.bottom() <= s.layout.height,
                "{w} {}",
                h.label
            );
            for b in &s.ui.hits[..i] {
                assert_ne!(h.id, b.id);
                assert!(!b.rect.contains(r.cx(), r.cy()));
            }
        }
        assert!(matches!(
            s.ui.hit(SLIDERS).unwrap().role,
            Role::Slider { .. }
        ));
        s.show_keyboard(true);
        s.toggle_commands();
        s.components
            .field(forma_studio::commands::QUERY)
            .unwrap()
            .replace("accent mixer");
        s.submit_field(forma_studio::commands::QUERY);
        assert!(s.components.accent.visible);
    }
}

#[test]
fn header_swatches_include_iris_and_leave_the_mixer_accessible() {
    let mut s = Studio::default();
    s.show_keyboard(true);
    s.resize_viewport(300., 760., 1.);
    for light in [false, true] {
        if light {
            s.apply(Action::Activate(id::THEME));
        }
        for (name, dark, day) in forma_engine::tokens::ACCENTS {
            s.apply(Action::Activate(id::COLOR));
            s.render(2.);
            let hit = s.ui.hits.iter().find(|h| h.label == name).unwrap();
            let r = hit.rect;
            assert!(r.x >= 0. && r.right() <= 300.);
            assert_ne!(hit.id, OPEN);
            for phase in [1, 2] {
                s.pointer(phase, r.cx(), r.cy());
            }
            s.render(2.);
            assert!(!s.components.accent.visible);
            assert_eq!(s.ui.theme.accent, if light { day } else { dark }, "{name}");
        }
    }
}
