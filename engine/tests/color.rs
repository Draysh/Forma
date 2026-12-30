use forma_engine::{contrast, Action, ColorPicker, Theme};

#[test]
fn hex_round_trip_and_contrast() {
    for ink in (0..=0xffffff)
        .step_by(1733)
        .chain([0x010101, 0xffffff, 0x0000fe, 0xfffffe, 0xada7ff])
    {
        let c = ColorPicker::new(ink);
        assert_eq!(c.rgb(), ink);
        assert_eq!(ColorPicker::parse_hex(&c.hex()), Some(ink));
        for light in [false, true] {
            let paper = Theme::new(light, 0).paper;
            assert!(contrast(c.accent(light), paper) >= 4.5);
            if contrast(ink, paper) >= 4.5 {
                assert_eq!(c.accent(light), ink);
            }
        }
    }
    assert!((contrast(0, 0xffffff) - 21.).abs() < 1e-5);
}
#[test]
fn shorthand_and_invalid_hex() {
    assert_eq!(ColorPicker::parse_hex(" #3cF "), Some(0x33ccff));
    assert_eq!(ColorPicker::parse_hex("ABCDEF"), Some(0xabcdef));
    for raw in [
        "##abc", "#1f", "#ff00zz", "#ééé", "-12345", "", "fff0", "0xfdfd", "11223344",
    ] {
        assert_eq!(ColorPicker::parse_hex(raw), None);
    }
}
#[test]
fn hue_survives_the_neutral_axis_and_black() {
    let mut c = ColorPicker::new(0x00ff00);
    c.apply(18, Action::Set(20, -1.));
    assert_eq!(c.rgb(), 0);
    c.apply(18, Action::Set(18, 240.));
    c.apply(18, Action::Set(20, 50.));
    assert_eq!(c.rgb(), 0xff);
    c.apply(18, Action::Set(19, 0.));
    c.apply(18, Action::Set(19, 100.));
    assert_eq!(c.rgb(), 0xff);
    assert!(!c.apply(18, Action::Set(21, 0.)));
    assert!(!c.apply(18, Action::Set(18, f32::NAN)));
}

#[test]
fn low_contrast_accents_keep_hue_and_saturation() {
    for (seed, light) in [(0x740015, false), (0x001176, false), (0x00ffae, true)] {
        let picker = ColorPicker::new(seed);
        let adjusted = ColorPicker::new(picker.accent(light));
        assert_ne!(adjusted.rgb(), seed);
        assert!((picker.hsl()[0] - adjusted.hsl()[0]).abs() < 1.);
        assert!((picker.hsl()[1] - adjusted.hsl()[1]).abs() < 1.);
        assert_eq!(picker.rgb(), seed);
    }
}

#[test]
fn defaults_and_preset_button_inks() {
    let t = Theme::default();
    assert_eq!((t.paper, t.accent), (0x060607, 0xff1744));
    for (name, dark, light) in forma_engine::tokens::ACCENTS {
        for t in [Theme::new(false, dark), Theme::new(true, light)] {
            assert!(contrast(t.on_accent(), t.accent) >= 4.5, "{name}");
            assert!(contrast(t.accent, t.paper) >= 4.5, "{name}");
        }
    }
}
