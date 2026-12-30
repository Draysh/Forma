use forma_engine::{Action, Role};
use forma_studio::{id::*, Studio, PRESETS};

fn demo() -> Studio {
    let mut s = Studio::default();
    s.resize(985., 1.);
    assert!(!s.render(0.));
    s
}
#[test]
fn hitboxes_follow_small_and_large_layouts() {
    let mut s = demo();
    for width in [320., 390., 559., 560., 754., 755., 1280., 1920.] {
        s.resize(width, 1.);
        s.render(0.);
        for a in &s.ui.hits {
            assert!(
                a.rect.x >= 0. && a.rect.right() <= width && a.rect.bottom() <= s.layout.height,
                "{}",
                a.label
            );
            for b in &s.ui.hits {
                if a.id == b.id {
                    continue;
                }
                assert!(
                    !a.rect.contains(b.rect.cx(), b.rect.cy()),
                    "{} covers {} at {width}",
                    a.label,
                    b.label
                );
            }
        }
    }
}
#[test]
fn pointer_cancel_and_drag_out_do_not_activate() {
    let mut s = demo();
    let r = s.ui.hit(TUNE).unwrap().rect;
    for phase in [2, 3] {
        s.pointer(1, r.cx(), r.cy());
        s.pointer(phase, 0., 0.);
        assert!(s.tuned);
        assert!(!s.ui.pressed(TUNE));
    }
    s.pointer(1, r.cx(), r.cy());
    s.pointer(2, r.cx(), r.cy());
    assert!(!s.tuned);
}
#[test]
fn simultaneous_and_subframe_keypresses() {
    let mut s = demo();
    s.key(KEY, true);
    s.key(KEY + 1, true);
    assert!(s.ui.pressed(KEY) && s.ui.pressed(KEY + 1));
    s.key(KEY, false);
    assert!(s.playing && !s.ui.pressed(KEY) && s.ui.pressed(KEY + 1));
    s.key(KEY + 1, false);
    s.playing = false;
    assert!(s.render(1. / 120.));
    assert!(s.ui.moving);
    for _ in 0..180 {
        s.render(1. / 60.);
    }
    assert!(!s.render(1. / 60.));
}
#[test]
fn scrub_press_export_and_reduction() {
    let mut s = demo();
    s.apply(Action::Activate(PRESET + 2));
    assert_eq!(s.spring, PRESETS[2]);
    assert!(s.render(0.04));
    let graph = s.ui.hit(GRAPH).unwrap().rect;
    s.pointer(1, graph.cx(), graph.cy());
    s.pointer(2, graph.cx(), graph.cy());
    assert!(!s.playing && (s.position / s.duration - 0.5).abs() < 0.001);
    let knob = s.ui.hit(DAMPING).unwrap().rect;
    s.pointer(1, knob.cx(), knob.cy());
    s.pointer(2, knob.right() + 50., knob.cy());
    assert_eq!(s.spring.damping, 75.);
    s.render(0.01);
    assert_eq!(s.ui.hit(PRESET + 2).unwrap().role, Role::Choice(false));
    s.apply(Action::Activate(RUST));
    assert!(s.copy.take().unwrap().ends_with("400.0, 75.0);"));
    s.apply(Action::Activate(COPY));
    assert!(s.copy.take().unwrap().contains(&s.spring.css()));
    s.copied(true);
    s.render(1.4);
    assert_eq!(s.timeout(), 0.);
    s.set_os_reduce(true);
    s.apply(Action::Activate(PRESET));
    assert!(!s.render(0.02));
    assert!(!s.playing);
    assert!(s.ui.hit(REDUCE).is_none());
}

#[test]
fn keyboard_is_an_independent_layout_and_exports_the_visible_style() {
    let mut s = demo();
    s.show_keyboard(true);
    for w in [300., 320., 390., 499., 500., 752., 1920.] {
        s.resize(w, 1.25);
        s.render(0.);
        assert!(s.ui.hit(GRAPH).is_none());
        for h in &s.ui.hits {
            assert!(h.rect.x >= 0. && h.rect.right() <= w && h.rect.bottom() < s.layout.height);
        }
    }
    s.apply(Action::Activate(PRESET + 2));
    s.apply(Action::Set(TRAVEL, 3.));
    s.apply(Action::Activate(LIGHTS));
    s.apply(Action::Activate(STYLE));
    let out = s.copy.take().unwrap();
    assert!(
        out.contains("travel: 3.0")
            && out.contains("400.0, 7.0")
            && out.contains("backlight: false")
    );
    s.apply(Action::Activate(RESET));
    assert_eq!(s.spring, PRESETS[1]);
    assert!(s.backlight && !s.playing);
    s.show_keyboard(false);
    s.render(1.);
    assert!(s.ui.hit(GRAPH).is_some());
}

#[test]
fn switch_drag_can_reverse_cancel_or_commit() {
    let mut s = demo();
    let r = s.ui.hit(TUNE).unwrap().rect;
    let (x, y) = (r.right() - 15., r.cy());
    for end in [0., 1., 2.] {
        s.pointer(1, x, y);
        s.pointer(0, x - 23., y);
        s.render(1. / 120.);
        if end == 0. {
            s.pointer(2, x, y);
        } else if end == 1. {
            s.pointer(3, x - 23., y);
        } else {
            s.pointer(2, x - 23., y);
        }
        assert_eq!(s.tuned, end != 2.);
        assert!(!s.render(2.));
    }
}

#[test]
fn slider_pickup_preserves_grip_offset() {
    let mut s = demo();
    let r = s.ui.hit(STIFFNESS).unwrap().rect;
    let x = r.x + 13. + (r.w - 26.) * (320. - 40.) / 380. + 11.;
    s.pointer(1, x, r.cy());
    assert_eq!(s.spring.stiffness, 320.);
    s.pointer(2, x - (r.w - 26.) / 10., r.cy());
    assert_eq!(s.spring.stiffness, 282.);
}

#[test]
fn reduced_motion_preserves_key_geometry_and_stops_waves() {
    let mut s = demo();
    s.show_keyboard(true);
    s.set_os_reduce(true);
    assert!(!s.render(0.));
    let face = s.ui.hit(KEY).unwrap().rect;
    let original = s.image.clone();
    s.key(KEY, true);
    assert!(!s.render(0.03));
    let held = s.ui.hit(KEY).unwrap().rect;
    assert_eq!(
        (face.x, face.y, face.w, face.h),
        (held.x, held.y, held.w, held.h)
    );
    assert!(original.data() != s.image.data());
    s.key(KEY, false);
    assert!(!s.render(0.01));
    assert!(original.data() == s.image.data());
}

#[test]
fn study_links_controls_across_sizes_and_supports_motion_preferences() {
    use forma_studio::materials::*;
    let mut s = demo();
    s.show_materials();
    for width in [300., 320., 390., 859., 860., 910., 1360., 1920.] {
        s.resize(width, 1.);
        s.render(0.);
        for a in &s.ui.hits {
            assert!(
                a.rect.x >= 0. && a.rect.right() <= width && a.rect.bottom() <= s.layout.height,
                "{}",
                a.label
            );
            for b in &s.ui.hits {
                if a.id != b.id {
                    assert!(!a.rect.contains(b.rect.cx(), b.rect.cy()));
                }
            }
        }
    }
    s.apply(Action::Activate(FIRST + STRIDE * 2 + 2));
    s.apply(Action::Set(FIRST + STARS, 35.));
    s.apply(Action::Activate(FIRST + STRIDE + FLIES));
    assert!(s.render(0.016));
    assert_eq!(
        s.ui.step(FIRST + STRIDE + STARS, 1),
        Some(Action::Set(FIRST + STRIDE + STARS, 36.))
    );
    s.render(2.);
    for id in [FIRST, FIRST + STRIDE, FIRST + 2 * STRIDE] {
        assert_eq!(s.ui.hit(id + 2).unwrap().role, Role::Choice(true));
        assert_eq!(s.ui.hit(id + FLIES).unwrap().role, Role::Toggle(false));
        assert_eq!(
            s.ui.hit(id + STARS).unwrap().role,
            Role::Slider {
                min: 0.,
                max: 100.,
                value: 35.
            }
        );
    }
    assert!(s.timeout() > 0.);
    s.apply(Action::Activate(PAUSE_SCENE));
    s.render(2.);
    let paused = s.image.clone();
    assert_eq!(s.timeout(), 0.);
    assert!(!s.render(0.1));
    assert_eq!(s.image.data(), paused.data());
    s.apply(Action::Activate(DEMO));
    assert!(s.render(0.25));
    assert!(s.image.data() != paused.data());
    s.set_os_reduce(true);
    assert!(!s.render(0.016));
    assert!(s.ui.hit(DEMO).is_none());
    s.key(KEY, true);
    assert_eq!(s.study.hour, 0);
    s.show_keyboard(true);
    s.render(2.);
    assert!(s.ui.hit(FIRST).is_none());
    assert!(s.ui.hit(COMPARE).is_some());
}

#[test]
fn isolated_controls_are_idle_and_replay_returns_to_current_settings() {
    use forma_studio::materials::*;
    let mut s = demo();
    s.show_comparison(true);
    for width in [300., 320., 349., 350., 389., 390., 440., 859., 860., 1360.] {
        s.resize(width, 1.);
        assert!(!s.render(2.));
        assert_eq!(s.timeout(), 0.);
        assert!(s.ui.hit(DEMO).is_none());
        for a in &s.ui.hits {
            let r = a.rect;
            assert!(
                r.x >= 0. && r.right() <= width && r.y >= 0. && r.bottom() <= s.layout.height,
                "{}",
                a.label
            );
            for b in &s.ui.hits {
                if a.id != b.id {
                    assert!(
                        !r.contains(b.rect.cx(), b.rect.cy()),
                        "{} covers {} at {width}",
                        a.label,
                        b.label
                    );
                }
            }
        }
    }
    s.apply(Action::Activate(FIRST + 2));
    s.apply(Action::Set(FIRST + STARS, 42.));
    s.apply(Action::Activate(FIRST + FLIES));
    s.render(2.);
    let before = s.image.clone();
    s.apply(Action::Activate(RUN));
    for _ in 0..70 {
        s.render(1. / 60.);
    }
    assert_eq!(s.ui.hit(RUN).unwrap().label, "Stop preview");
    assert_ne!(s.study.stars, 42.);
    assert!(s.study.flies);
    for _ in 0..50 {
        s.render(0.08);
    }
    assert!(!s.render(0.1));
    assert_eq!(s.ui.hit(RUN).unwrap().label, "Play motion");
    assert_eq!(
        (s.study.hour, s.study.stars, s.study.flies),
        (2, 42., false)
    );
    assert!(s.image.data() == before.data());
    s.apply(Action::Activate(SCENE));
    s.render(0.);
    assert!(s.ui.hit(DEMO).is_some());
    assert_eq!(s.study.stars, 42.);
}
#[test]
fn user_input_interrupts_the_preview_and_reduced_motion_skips_flourishes() {
    use forma_studio::materials::*;
    let mut s = demo();
    s.show_comparison(true);
    s.render(0.);
    s.apply(Action::Activate(RUN));
    s.render(0.36);
    s.key(KEY, true);
    s.key(KEY, false);
    s.render(1.);
    assert_eq!(s.study.hour, 0);
    assert_eq!(s.ui.hit(RUN).unwrap().label, "Play motion");
    s.set_os_reduce(true);
    s.apply(Action::Activate(FIRST + FLIES));
    s.apply(Action::Activate(FIRST + 1));
    s.apply(Action::Set(FIRST + STARS, 94.));
    assert!(!s.render(0.016));
    assert!(s.ui.hit(RUN).is_none());
    assert_eq!(s.timeout(), 0.);
    let still = s.image.clone();
    assert!(!s.render(0.1));
    assert!(s.image.data() == still.data());
}

#[test]
fn preset_editor_works_in_a_narrow_layout_and_does_not_change_the_global_finish() {
    use forma_studio::components::*;
    let mut s = demo();
    s.apply(Action::Activate(EXPLORE));
    for width in [300., 390., 639., 779., 780., 1120., 1360.] {
        s.resize(width, 1.);
        assert!(!s.render(1.));
        assert_eq!(s.ui.finish, forma_engine::Finish::Balanced);
        let bounds = s.layout;
        for a in &s.ui.hits {
            assert!(
                a.rect.x >= 0. && a.rect.right() <= width && a.rect.bottom() <= bounds.height,
                "{}",
                a.label
            );
            for b in &s.ui.hits {
                if a.id != b.id {
                    assert!(
                        !a.rect.contains(b.rect.cx(), b.rect.cy()),
                        "{} covers {} at {width}",
                        a.label,
                        b.label
                    );
                }
            }
        }
    }
    let r = s.ui.hit(NAME).unwrap().rect;
    for phase in [1, 2] {
        s.pointer(phase, r.x + 51., r.cy());
    }
    assert_eq!(s.ui.focus, Some(NAME));
    s.components.name.replace("a");
    assert_eq!(s.components.name.value(), "aMoonrise");
    s.components.tag.replace("blue | light");
    s.apply(Action::Activate(CHECK + 2));
    assert!(s.render(0.02));
    s.apply(Action::Activate(LOVE));
    s.apply(Action::Set(AMP, 36.));
    s.apply(Action::Activate(CLONE));
    let copied = s.copy.take().unwrap();
    assert!(
        copied.contains("blue | light")
            && copied.contains("\"favorite\": true")
            && copied.contains("\"trail\": true")
            && copied.contains("\"amplitude\": 36")
    );
    s.apply(Action::Activate(START));
    assert!(s.render(1.));
    s.apply(Action::Activate(RESTORE));
    assert!(!s.render(2.));
    assert_eq!(s.components.name.value(), "Moonrise");
    s.show_keyboard(false);
    assert!(!s.components.visible);
}

#[test]
fn menu_handles_keys_pointer_escape_and_reduced_motion() {
    use forma_studio::components::*;
    let mut s = demo();
    s.show_components();
    s.set_os_reduce(true);
    assert!(!s.render(0.01));
    s.ui.focus = Some(SHAPE);
    assert_eq!(s.menu_key(1), Some(OPTIONS));
    assert!(!s.render(0.01));
    assert_eq!(s.menu_key(-1), Some(OPTIONS + 2));
    for down in [true, false] {
        s.key(OPTIONS + 2, down);
    }
    assert_eq!(s.components.shape, 2);
    assert_eq!(s.ui.focus, Some(SHAPE));
    assert!(!s.render(0.01));
    assert!(s.ui.hit(OPTIONS).is_none());
    s.apply(Action::Activate(SPEED));
    s.render(0.01);
    let r = s.ui.hit(OPTIONS + 12).unwrap().rect;
    for phase in [1, 2] {
        s.pointer(phase, r.cx(), r.cy());
    }
    assert_eq!(s.components.choice(SPEED), 2);
    s.apply(Action::Activate(SPEED));
    s.cancel();
    assert_eq!(s.components.menu, None);
    assert!(!s.render(0.01));
}

#[test]
fn effects_preview_reacts_once_and_does_not_change_form_values() {
    use forma_studio::components::*;
    let mut s = demo();
    s.show_components();
    s.resize(390., 1.);
    s.render(2.);
    let original = s.components.preset();
    let rest = s.image.clone();
    for down in [true, false] {
        s.key(PET, down);
    }
    assert!(s.render(0.26));
    assert!(s.image.data() != rest.data());
    assert_eq!(s.components.preset(), original);
    assert!(!s.render(2.));
    assert!(s.image.data() == rest.data());
    for id in [CHECK, CHECK + 1, CHECK + 2] {
        s.apply(Action::Activate(id));
        assert!(s.render(0.64));
        assert!(!s.render(2.));
    }
    s.set_os_reduce(true);
    let still = s.image.clone();
    s.apply(Action::Activate(PET));
    assert!(!s.render(0.06));
    assert!(s.image.data() == still.data());
    s.apply(Action::Activate(CHECK));
    assert!(!s.render(0.06));
}
