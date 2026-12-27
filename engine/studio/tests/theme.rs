use forma_engine::{Action, Controls, Finish, Material};
use forma_studio::{accent, designer::*, id, Studio};

fn setup() -> Studio {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_designer();
    s.resize_viewport(1080., 720., 1.);
    s.render(3.);
    s
}
#[test]
fn export_matches_preview_and_keeps_interaction_state() {
    let mut s = setup();
    let mut consumer = Controls::default();
    consumer.focus = Some(43);
    consumer.reduced = true;
    for ink in [None, Some(0x7ae7d2)] {
        if let Some(rgb) = ink {
            s.set_ink(rgb);
        }
        for (i, mat) in [Material::Solid, Material::Glass, Material::Liquid]
            .into_iter()
            .enumerate()
        {
            s.apply(Action::Activate(MATERIAL + i as u32));
            for (j, finish) in [Finish::Fluid, Finish::Balanced, Finish::Precise]
                .into_iter()
                .enumerate()
            {
                s.apply(Action::Activate(RESPONSE + j as u32));
                for _ in 0..2 {
                    s.apply(Action::Activate(id::THEME));
                    s.render(3.);
                    s.appearance().apply(&mut consumer, s.light);
                    assert_eq!(consumer.theme.accent, s.ui.theme.accent);
                    assert_eq!(consumer.theme.material(), mat);
                    assert_eq!(consumer.finish, finish);
                    assert_eq!(consumer.focus, Some(43));
                    assert!(consumer.reduced);
                    s.apply(Action::Activate(EXPORT));
                    assert_eq!(s.copy.take(), Some(s.theme_source()));
                }
            }
        }
    }
}
#[test]
fn remix_and_return_preserves_response_and_material() {
    let mut s = setup();
    s.apply(Action::Activate(RESPONSE));
    let before = s.appearance();
    s.apply(Action::Activate(MIX));
    s.render(3.);
    assert!(s.ui.hit(accent::REMIX).is_some());
    s.apply(Action::Activate(accent::REMIX));
    s.apply(Action::Activate(accent::BROWSE));
    s.render(3.);
    assert!(s.designer.visible);
    let after = s.appearance();
    assert_ne!(before.dark_accent, after.dark_accent);
    assert_eq!(before.material, after.material);
    assert_eq!(after.finish, Finish::Fluid);
    s.apply(Action::Activate(accent::BROWSE));
    s.render(3.);
    assert!(!s.designer.visible);
    assert_eq!(s.appearance(), after);
    s.show_materials();
    s.render(3.);
    assert_eq!(s.appearance(), after);
}
#[test]
fn preview_motion_settles_and_does_not_change_export() {
    let mut s = setup();
    let source = s.theme_source();
    for action in [
        Action::Activate(LIGHTS),
        Action::Activate(SCENE),
        Action::Set(SKY, 12.),
    ] {
        s.apply(action);
        assert!(s.render(0.02));
        assert!(!s.render(3.));
    }
    s.set_os_reduce(true);
    s.apply(Action::Activate(SCENE));
    assert!(!s.render(0.01));
    assert_eq!(s.theme_source(), source);
}
#[test]
fn editor_fits_and_invalid_edits_block_copy() {
    let mut s = setup();
    for (w, h) in [(390., 844.), (639., 1309.), (858., 668.), (1280., 800.)] {
        s.resize_viewport(w, h, 1.);
        s.render(3.);
        for id in [
            SKY,
            LIGHTS,
            SCENE,
            accent::HEX,
            MIX,
            MATERIAL + 2,
            RESPONSE + 2,
            EXPORT,
            accent::BROWSE,
        ] {
            let r = s.ui.hit(id).unwrap().rect;
            assert!(
                r.x >= 0. && r.y >= 0. && r.right() <= w && r.bottom() <= h,
                "{id} at {w} {r:?}"
            );
        }
    }
    let f = s.components.field(accent::HEX).unwrap();
    f.select(0, usize::MAX);
    f.replace("#12x");
    s.render(3.);
    assert!(s.ui.hit(EXPORT).is_none());
    s.apply(Action::Activate(EXPORT));
    assert!(s.copy.is_none());
}
