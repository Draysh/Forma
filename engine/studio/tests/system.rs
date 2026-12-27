use forma_engine::{Action::*, ControlState, Design, Role};
use forma_studio::{designer, id, system::*, Studio};
fn setup() -> Studio {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_system();
    s.resize_viewport(1120., 720., 1.);
    s.render(3.);
    s
}
fn click(s: &mut Studio, id: u32) {
    let r = s.ui.hit(id).unwrap().rect;
    s.pointer(1, r.cx(), r.cy());
    s.pointer(2, r.cx(), r.cy());
    s.render(3.);
}
#[test]
fn choices_follow_the_user_across_tools_and_export() {
    let mut s = setup();
    for id in [DENSITY, TEXT + 2, CORNERS, OPTICS + 2, PLAYFUL] {
        click(&mut s, id)
    }
    let d = s.ui.theme.design;
    let src = s.theme_source();
    for part in [
        "Density::Compact",
        "TypeSize::Large",
        "Corners::Crisp",
        "Optics::Frosted",
        "playful: false",
    ] {
        assert!(src.contains(part), "{part}")
    }
    click(&mut s, designer::EXPORT);
    assert_eq!(s.copy.take(), Some(src));
    click(&mut s, designer::OPEN);
    click(&mut s, designer::RESPONSE);
    click(&mut s, id::THEME);
    assert_eq!(s.ui.theme.design, d);
    click(&mut s, OPEN);
    for f in [
        Studio::show_reel,
        Studio::show_postcards,
        Studio::show_nightfall,
        Studio::show_system,
    ] {
        f(&mut s);
        s.render(3.);
        assert_eq!(s.ui.theme.design, d);
    }
    let appearance = s.appearance();
    click(&mut s, RESET);
    assert_eq!(s.ui.theme.design, Design::default());
    assert_eq!(s.appearance(), appearance);
}
#[test]
fn changing_preview_never_changes_export_or_overrides_reduced_motion() {
    let mut s = setup();
    let src = s.theme_source();
    click(&mut s, SCAN);
    assert!(matches!(
        s.ui.hit(TUNE).unwrap().role,
        Role::Slider { value: 89., .. }
    ));
    s.apply(Activate(POWER));
    assert!(s.render(0.01));
    assert!(!s.render(3.));
    s.set_os_reduce(true);
    s.apply(Activate(SCAN));
    assert!(!s.render(0.01));
    assert_eq!(s.theme_source(), src);
    s.set_glass(false);
    s.render(1.);
    assert_eq!(s.ui.hit(OPTICS).unwrap().state, ControlState::Disabled);
}
#[test]
fn layouts_fit_at_all_densities_and_scales() {
    let mut s = setup();
    for (w, h) in [
        (300., 660.),
        (390., 844.),
        (639., 1309.),
        (858., 668.),
        (900., 600.),
        (1280., 800.),
    ] {
        s.resize_viewport(w, h, 1.25);
        for i in 0..3 {
            for group in 0..4 {
                s.set_design_choice(group, i)
            }
            s.render(3.);
            for hit in &s.ui.hits {
                let r = hit.rect;
                assert!(
                    r.x >= 0. && r.y >= 0. && r.right() <= w + 0.1 && r.bottom() <= s.layout.height,
                    "{} at {w} {r:?} {}",
                    hit.label,
                    s.layout.height
                );
            }
            for (a, b) in [
                (SCAN, POWER),
                (POWER, TUNE),
                (TUNE, DENSITY),
                (OPTICS, PLAYFUL),
                (PLAYFUL, designer::EXPORT),
            ] {
                let first = s.ui.hit(a).unwrap().rect;
                let next = s.ui.hit(b).unwrap().rect;
                assert!(
                    first.bottom() <= next.y || first.right() <= next.x,
                    "{a} {b} {w}"
                );
            }
            assert!(
                s.ui.hit(RESET).unwrap().rect.right() <= s.ui.hit(designer::OPEN).unwrap().rect.x
            );
        }
    }
}
