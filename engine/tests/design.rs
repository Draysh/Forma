use forma_engine::*;
#[test]
fn semantic_colors_and_scale_work_in_both_modes() {
    for light in [false, true] {
        let t = Theme::new(light, 0x7ae7d2);
        let c = t.status;
        for ink in [t.ink, t.secondary, c.danger, c.record, c.success, c.warning] {
            assert!(contrast(ink, t.paper) >= 4.5, "{ink:x}");
        }
        let mut ui = Controls::default();
        ui.theme = t;
        ui.with_state(ControlState::Destructive, |u| {
            assert_eq!(u.theme.ink, c.danger)
        });
        assert_eq!(ui.theme.ink, t.ink);
        for density in [Density::Compact, Density::Standard, Density::Spacious] {
            for text in [TypeSize::Small, TypeSize::Regular, TypeSize::Large] {
                let d = Design {
                    density,
                    text,
                    ..Default::default()
                };
                assert!(d.caption() < d.label() && d.label() < d.body() && d.body() < d.title());
                assert!(d.row() > d.body() + 14. && d.gap() < d.padding());
            }
        }
    }
}

#[test]
fn changing_glass_profile_never_reuses_another_lens() {
    let fonts = Fonts::default();
    let frame = |fonts: &Fonts, optics: Optics, liquid: bool| {
        let mut im = Surface::new(280, 160).unwrap();
        let mut t = Theme {
            glass: true,
            liquid,
            ..Default::default()
        };
        t.design.optics = optics;
        im.fill(rgb(t.paper));
        let mut p = Canvas {
            fonts,
            pixels: &mut im,
            scale: 1.25,
        };
        p.round(rect(39., 8., 29., 81.), 3., t.accent);
        p.surface(rect(37., 15., 94., 60.), 12., t.well, t, Layer::Button);
        im
    };
    for liquid in [true, false] {
        let mut previous: Option<Surface> = None;
        for optics in [
            Optics::Clear,
            Optics::Frosted,
            Optics::Balanced,
            Optics::Clear,
        ] {
            let im = frame(&fonts, optics, liquid);
            assert!(im.data() == frame(&Fonts::default(), optics, liquid).data());
            if let Some(old) = previous {
                assert!(old.data() != im.data())
            }
            previous = Some(im);
        }
    }
}

#[test]
fn styled_text_preserves_cluster_hit_testing_and_caret() {
    let fonts = Fonts::default();
    let mut surface = Surface::new(500, 100).unwrap();
    let mut p = Canvas {
        fonts: &fonts,
        pixels: &mut surface,
        scale: 1.25,
    };
    let mut field = TextField::new("Café 🌒", 25);
    let mut ui = Controls::default();
    ui.focus = Some(1);
    let mut last = 0.;
    for text in [TypeSize::Small, TypeSize::Regular, TypeSize::Large] {
        let design = Design {
            text,
            ..Default::default()
        };
        design.apply(
            &mut ui,
            Appearance::from_ink(0x303030, Material::Liquid, Finish::Fluid),
            false,
        );
        ui.begin(1.);
        field.select(4, 4);
        ui.text_input(
            &mut p,
            1,
            rect(5., 5., 360., 54.),
            Item::new("Name", Glyph::Square),
            &mut field,
            false,
        );
        let x = field.caret_x();
        assert!(x > last);
        last = x;
        field.select(0, 0);
        field.select_at(x, false);
        assert_eq!(field.selection(), (4, 4));
        assert_eq!(ui.focus, Some(1));
    }
}

#[test]
fn playful_switch_is_independent_of_host_motion_preference() {
    let mut ui = Controls::default();
    let a = Appearance::from_ink(0x8844bb, Material::Liquid, Finish::Balanced);
    let d = Design {
        playful: false,
        ..Default::default()
    };
    d.apply(&mut ui, a, false);
    assert!(!ui.playful());
    ui.begin(1.);
    ui.animate(9, 1, 0., ui.feel.glide);
    ui.begin(0.01);
    let pos = ui.animate(9, 1, 1., ui.feel.glide);
    assert!(pos > 0. && pos < 1. && ui.moving);
    ui.reduced = true;
    Design::default().apply(&mut ui, a, true);
    assert!(ui.reduced && !ui.playful());
    ui.begin(0.01);
    assert_eq!(ui.animate(9, 1, 1., ui.feel.glide), 1.);
    assert!(!ui.moving);
}
