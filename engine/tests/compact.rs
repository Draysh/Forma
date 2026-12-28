use forma_engine::{
    rect, Action, Canvas, Continuous, ControlState, Controls, Fonts, GainRow, Role, Surface,
};

#[test]
fn continuous_mapping_is_local_to_this_frame_and_control() {
    let mut ui = Controls::default();
    let mut image = Surface::new(220, 80).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        scale: 1.,
        fonts: &Fonts::default(),
    };
    let area = rect(10., 10., 180., 22.);
    let range = Continuous {
        min: -1.,
        max: 1.,
        value: 0.375,
        key_step: 0.125,
    };
    ui.begin(0.);
    ui.compact_slider(&mut p, 1, area, "Pan", range);
    assert_eq!(ui.step(1, 1), Some(Action::Set(1, 0.5)));
    assert_eq!(ui.step(1, -100000), Some(Action::Set(1, -1.)));
    assert_eq!(ui.pointer(1, 10., 22.), Some(Action::Set(1, -1.)));
    assert_eq!(ui.pointer(0, 122.5, 22.), Some(Action::Set(1, 0.25)));
    assert_eq!(ui.pointer(2, 190., 22.), Some(Action::Set(1, 1.)));
    ui.begin(0.);
    ui.with_state(ControlState::Disabled, |ui| {
        ui.compact_slider(&mut p, 1, area, "Pan", range)
    });
    assert_eq!(ui.step(1, 1), None);
    assert_eq!(ui.pointer(1, 10., 22.), None);
    ui.begin(0.);
    ui.register(
        1,
        area,
        "Volume",
        Role::Slider {
            min: 0.,
            max: 100.,
            value: 41.,
        },
    );
    assert_eq!(ui.step(1, 1), Some(Action::Set(1, 42.)));
    assert_eq!(ui.slider_step(1), None);
    ui.compact_slider(
        &mut p,
        2,
        area,
        "Invalid",
        Continuous {
            key_step: 0.,
            ..range
        },
    );
    assert!(ui.hit(2).is_none());
}

#[test]
fn full_name_and_value_survive_short_labels_and_reduced_motion() {
    let mut ui = Controls::default();
    ui.reduced = true;
    let mut image = Surface::new(336, 80).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        scale: 2.,
        fonts: &Fonts::default(),
    };
    let name = "Main e\u{301}dit · left microphone";
    for muted in [false, true] {
        ui.begin(0.1);
        ui.gain_row(
            &mut p,
            [1, 2],
            rect(0., 0., 168., 40.),
            GainRow {
                name,
                gain: 73.456,
                muted,
            },
        );
        ui.finish(&mut p);
        assert!(ui.hit(1).unwrap().label.ends_with(name));
        assert_eq!(
            ui.hit(2).unwrap().role,
            Role::Slider {
                min: 0.,
                max: 200.,
                value: 73.456
            }
        );
        assert!(!ui.moving);
    }
}

#[test]
fn compact_actions_and_choices_keep_semantic_labels_and_finish_animating() {
    use forma_engine::{ButtonStyle, Glyph, Item, SettingRow};
    let mut ui = Controls::default();
    let mut image = Surface::new(340, 280).unwrap();
    let fonts = Fonts::default();
    let mut p = Canvas {
        pixels: &mut image,
        scale: 1.,
        fonts: &fonts,
    };
    let row = SettingRow {
        label: "Custom size",
        detail: "Normal",
        value: "0 MB",
        error: Some("Enter 1 to 4000 MB."),
    };
    for frame in 0..100 {
        ui.begin(1. / 60.);
        ui.compact_button(
            &mut p,
            1,
            rect(5., 5., 32., 32.),
            "Reset settings",
            Some(Glyph::Reset),
            ButtonStyle::Icon,
        );
        ui.compact_button(
            &mut p,
            2,
            rect(50., 5., 110., 32.),
            "Cancel",
            None,
            ButtonStyle::Destructive,
        );
        ui.compact_dropdown(&mut p, 3, rect(5., 44., 240., 34.), row, frame >= 1);
        ui.compact_choices(&mut p, 4, rect(5., 82., 270., 66.), &[row], 0);
        ui.compact_menu(
            &mut p,
            5,
            rect(5., 155., 240., 95.),
            &[
                (Item::new("Remove", Glyph::Remove), "Del", true),
                (Item::new("Copy", Glyph::Copy), "", false),
            ],
        );
        ui.finish(&mut p);
        if frame == 0 {
            ui.pointer(1, 14., 19.);
        }
        if frame == 2 {
            assert_eq!(ui.pointer(2, 14., 19.), Some(Action::Activate(1)));
        }
    }
    assert_eq!(ui.hit(1).unwrap().label, "Reset settings");
    assert_eq!(ui.hit(2).unwrap().state, ControlState::Destructive);
    assert_eq!(ui.description(3).unwrap(), "0 MB Enter 1 to 4000 MB.");
    assert_eq!(ui.hit(3).unwrap().role, Role::Dropdown(true));
    assert!(ui.description(4).unwrap().contains("Enter 1"));
    assert_eq!(ui.hit(5).unwrap().state, ControlState::Destructive);
    assert!(!ui.moving);
}
