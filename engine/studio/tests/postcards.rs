use forma_engine::{Action::*, ControlState, Role, Surface};
use forma_studio::{postcards::*, Studio};
fn setup() -> Studio {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_postcards();
    s.resize_viewport(1080., 710., 1.);
    assert!(!s.render(3.));
    s
}
fn click(s: &mut Studio, id: u32) {
    let r = s.ui.hit(id).unwrap().rect;
    s.pointer(1, r.cx(), r.cy());
    s.pointer(2, r.cx(), r.cy());
    s.render(0.5);
}
fn edit(s: &mut Studio, id: u32, value: &str) {
    let f = s.components.field(id).unwrap();
    f.select(0, usize::MAX);
    f.replace(value);
}
fn preset(s: &mut Studio) -> Vec<u8> {
    s.apply(Activate(SAVE));
    s.components.postcards.output.take().unwrap().1
}
#[test]
fn one_drag_one_undo_and_split_capture() {
    let mut s = setup();
    let original = preset(&mut s);
    let r = s.ui.hit(POSITION).unwrap().rect;
    s.pointer(1, r.x + 20., r.cy());
    for i in 1..8 {
        s.pointer(0, r.x + 20. + 20. * i as f32, r.cy());
        s.render(0.016);
    }
    s.pointer(2, r.right(), r.cy());
    s.render(1.);
    assert_ne!(original, preset(&mut s));
    click(&mut s, UNDO);
    assert_eq!(original, preset(&mut s));
    assert_eq!(s.ui.hit(UNDO).unwrap().state, ControlState::Disabled);
    click(&mut s, REDO);
    assert_ne!(original, preset(&mut s));
    let g = s.ui.hit(GRIP).unwrap().rect;
    s.pointer(1, g.cx(), g.cy());
    s.pointer(0, g.cx() + 29., g.cy() + 120.);
    s.pointer(2, g.cx() + 29., g.cy() + 120.);
    s.render(1.);
    let moved = s.ui.hit(GRIP).unwrap().rect.cx();
    assert!((moved - g.cx() - 29.).abs() < 0.1);
    click(&mut s, RAIL);
    assert!(s.ui.hit(GRIP).is_none());
    click(&mut s, RAIL);
    assert_eq!(s.ui.hit(GRIP).unwrap().rect.cx(), moved);
}
#[test]
fn menu_search_overlay_and_shortcuts() {
    let mut s = setup();
    click(&mut s, PALETTE);
    assert_eq!(s.ui.focus, Some(SEARCH));
    assert!(s.ui.hit(ART).is_none());
    edit(&mut s, SEARCH, "teal");
    s.submit_field(SEARCH);
    s.render(1.);
    assert!(s.ui.hit(PALETTE).unwrap().label.contains("Glacier"));
    assert_eq!(s.ui.focus, Some(PALETTE));
    let r = s.ui.hit(ART).unwrap().rect;
    assert!(s.components.postcards.context(&mut s.ui, r.cx(), r.cy()));
    s.render(1.);
    assert_eq!(s.ui.hits.len(), 3);
    s.cancel();
    s.render(1.);
    assert_eq!(s.ui.focus, Some(ART));
    click(&mut s, PAGE + 2);
    click(&mut s, RECORD);
    click(&mut s, RECORD);
    assert_eq!(s.components.postcards.overlay.top(), None);
    click(&mut s, RECORD);
    assert!(s.postcard_key('G', false, false, false));
    assert_eq!(s.components.postcards.overlay.top(), Some(RECORD));
    assert!(s.postcard_key('3', false, false, true));
    assert!(!s.postcard_key('3', false, false, false));
    assert!(s.postcard_key('3', false, false, true));
    s.render(1.);
    click(&mut s, PAGE + 1);
    click(&mut s, TITLE);
    assert!(!s.postcard_key('3', false, false, true));
}
#[test]
fn files_validate_before_replacement() {
    let mut s = setup();
    let original = preset(&mut s);
    click(&mut s, PAGE + 1);
    edit(&mut s, TITLE, "../");
    s.render(1.);
    assert_eq!(s.ui.hit(TITLE).unwrap().state, ControlState::Invalid);
    s.apply(Activate(SAVE));
    assert!(s.components.postcards.output.is_none());
    edit(&mut s, TITLE, "Blue line");
    edit(&mut s, TAG, "RAIL");
    s.submit_field(TAG);
    s.render(1.);
    assert_eq!(s.ui.hit(TAG).unwrap().state, ControlState::Invalid);
    edit(&mut s, TAG, "express");
    s.submit_field(TAG);
    s.render(1.);
    assert!(s.ui.hit(TAGS + 2).unwrap().label.contains("express"));
    let changed = preset(&mut s);
    assert_ne!(changed, original);
    let mut bad: serde_json::Value = serde_json::from_slice(&original).unwrap();
    bad["palette"] = 100.into();
    for data in [
        serde_json::to_vec(&bad).unwrap(),
        vec![0; 8193],
        b"{".to_vec(),
    ] {
        assert!(!s.components.postcards.import(&data));
        assert_eq!(changed, preset(&mut s));
    }
    assert!(s.components.postcards.import(&original));
    assert_eq!(original, preset(&mut s));
    s.apply(Activate(UNDO));
    assert_eq!(changed, preset(&mut s));
}
#[test]
fn numeric_drafts_cancel_and_actual_png() {
    let mut s = setup();
    click(&mut s, PAGE + 3);
    for text in ["", "9", "x", "257", "-1"] {
        edit(&mut s, SCALE, text);
        s.render(1.);
        assert_eq!(s.ui.hit(EXPORT).unwrap().state, ControlState::Disabled);
    }
    edit(&mut s, SCALE, "1");
    s.ui.focus = Some(SCALE);
    assert!(s.postcard_key('↑', false, false, false));
    s.render(1.);
    assert_eq!(s.components.field(SCALE).unwrap().value(), "2");
    click(&mut s, EXPORT);
    click(&mut s, EXPORT);
    s.render(4.);
    assert!(s.components.postcards.output.is_none());
    click(&mut s, EXPORT);
    for _ in 0..64 {
        s.render(0.016);
    }
    let (name, bytes) = s.components.postcards.output.take().unwrap();
    assert_eq!(name, "postcard-Night-express.png");
    let image = Surface::decode_png(&bytes).unwrap();
    assert_eq!((image.width(), image.height()), (640, 256));
    for row in image.data().chunks_exact(640 * 8) {
        assert_eq!(row[..640 * 4], row[640 * 4..]);
        for pair in row.chunks_exact(8) {
            assert_eq!(pair[..4], pair[4..]);
        }
    }
}
#[test]
fn controls_stay_inside_at_both_pane_limits_and_on_phones() {
    let mut s = setup();
    for (width, h) in [
        (300., 640.),
        (390., 844.),
        (830., 600.),
        (900., 600.),
        (1280., 800.),
    ] {
        s.resize_viewport(width, h, 1.25);
        for size in [187., 293.] {
            s.apply(Set(GRIP, size));
            for i in 0..4 {
                s.apply(Activate(PAGE + i));
                s.render(2.);
                assert_eq!(s.ui.hit(GRIP).is_some(), width >= 830.);
                for hit in &s.ui.hits {
                    let r = hit.rect;
                    assert!(
                        r.x >= 0.
                            && r.right() <= width + 0.1
                            && r.bottom() <= s.layout.height + 0.1,
                        "{} {width} {size} {r:?}",
                        hit.label
                    );
                    if let Role::Slider { min, max, value } = hit.role {
                        assert!((min..=max).contains(&value))
                    }
                }
            }
        }
    }
}

#[test]
fn edits_and_view_changes_drop_unfinished_exports() {
    let mut s = setup();
    click(&mut s, PAGE + 3);
    click(&mut s, EXPORT);
    edit(&mut s, SCALE, "6");
    s.render(0.01);
    assert_eq!(s.ui.hit(EXPORT).unwrap().label, "Export PNG");
    assert!(s.components.postcards.output.is_none());
    click(&mut s, EXPORT);
    s.show_nightfall();
    s.render(1.);
    s.show_postcards();
    s.render(1.);
    assert_eq!(s.ui.hit(EXPORT).unwrap().label, "Export PNG");
    assert!(s.components.postcards.output.is_none());
}
#[test]
fn motion_settles_and_reduced_motion_skips_the_trip() {
    let mut s = setup();
    let r = s.ui.hit(ART).unwrap().rect;
    let original = s.image.data().to_owned();
    s.apply(Activate(ART));
    assert!(s.render(0.65));
    assert!(s.image.data() != original.as_slice());
    s.render(4.);
    assert!(!s.render(1.));
    assert!(s.image.data() == original.as_slice());
    s.set_os_reduce(true);
    s.render(1.);
    s.apply(Activate(ART));
    s.render(0.65);
    let sample = |s: &Studio| {
        s.image.data()[r.y.ceil() as usize * s.image.width() as usize * 4
            ..r.bottom().floor() as usize * s.image.width() as usize * 4]
            .to_vec()
    };
    let still = sample(&s);
    s.render(0.75);
    assert!(sample(&s) == still);
}
