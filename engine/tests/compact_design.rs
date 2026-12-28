use forma_engine::{
    rect, Canvas, Controls, Corners, Density, Design, Fonts, Glyph, Item, MotionTokens, SettingRow,
    Surface, TypeSize,
};

#[test]
fn popup_geometry_matches_registered_hit_areas_at_every_density() {
    let fonts = Fonts::default();
    let mut image = Surface::new(700, 500).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        fonts: &fonts,
        scale: 1.25,
    };
    let mut ui = Controls::default();
    for density in [Density::Compact, Density::Standard, Density::Spacious] {
        ui.theme.design.density = density;
        let m = ui.theme.design.compact();
        let popup = rect(10., 10., 240., m.popup_height(3, false));
        let choices = rect(280., 10., 240., m.popup_height(3, true));
        ui.begin(0.);
        ui.compact_menu(
            &mut p,
            10,
            popup,
            &[(Item::new("Star", Glyph::Favorite), "S", false); 3],
        );
        ui.compact_choices(
            &mut p,
            20,
            choices,
            &[SettingRow {
                label: "Discord",
                detail: "Share",
                ..Default::default()
            }; 3],
            0,
        );
        ui.finish(&mut p);
        for (area, id, pitch) in [(popup, 10, m.row), (choices, 20, m.summary_row)] {
            for i in 0..3 {
                let b = m.popup_row(area, 3, i).unwrap();
                assert_eq!(b, ui.hit(id + i as u32).unwrap().rect);
                assert_eq!(b.h, pitch);
                assert_eq!(b.y, area.y + m.popup_inset + pitch * i as f32);
            }
            assert!(m.popup_row(area, 0, 0).is_none());
            assert!(m.popup_row(area, 3, 3).is_none());
            assert!(m.popup_row(rect(0., 0., 12., 10.), 1, 0).is_none());
        }
        assert_eq!(m.popup_height(0, false), 0.);
    }
}

#[test]
fn text_and_corner_preferences_keep_a_fixed_icon_grid_and_host_bounds() {
    let regular = Design::default().compact();
    assert_eq!(
        (regular.label, regular.detail, regular.action),
        (13., 12., 15.)
    );
    assert_eq!(
        (regular.button_label(36.), regular.button_label(40.)),
        (13., 15.)
    );
    assert_eq!(
        (
            regular.control_radius,
            regular.item_radius,
            regular.popup_radius
        ),
        (9., 8., 14.)
    );
    let large = Design {
        text: TypeSize::Large,
        corners: Corners::Round,
        ..Default::default()
    }
    .compact();
    assert!(
        large.label > regular.label
            && large.detail > regular.detail
            && large.action > regular.action
    );
    assert!(
        large.control_radius > regular.control_radius && large.popup_radius > regular.popup_radius
    );
    assert_eq!(regular.icon, large.icon);
    let bounds = rect(5., 8., 201., 91.);
    assert_eq!(
        regular.popup_row(bounds, 2, 1),
        large.popup_row(bounds, 2, 1)
    );
}

#[test]
fn motion_cues_end_before_the_change_clock_expires() {
    let delays = MotionTokens::TRANSPORT_DELAYS;
    assert_eq!(delays[0], 0.);
    assert!(delays.windows(2).all(|w| w[0] < w[1]));
    assert!(delays[3] + MotionTokens::TRANSPORT_HOP <= MotionTokens::WAVE);
    assert_eq!(MotionTokens::SLIDER_CREST * 2., MotionTokens::WAVE);
    for duration in [MotionTokens::GLASS_RELEASE, MotionTokens::TRANSPORT_HOP] {
        assert!(duration > 0. && duration <= MotionTokens::WAVE);
    }
}
