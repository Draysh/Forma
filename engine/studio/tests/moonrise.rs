use forma_engine::{Action, Id, Role};
use forma_studio::{moonrise::*, Studio};

fn panel(w: f32) -> Studio {
    let mut s = Studio::default();
    s.show_moonrise();
    s.resize_viewport(w, 700., 1.);
    s.render(1.);
    s
}
fn click(s: &mut Studio, id: Id) {
    let r = s.ui.hit(id).unwrap().rect;
    s.pointer(1, r.cx(), r.cy());
    s.pointer(2, r.cx(), r.cy());
    s.render(1.);
}

#[test]
fn size_tracks_continuously_then_snaps_and_accepts_arrows() {
    let mut s = panel(560.);
    let r = s.ui.hit(SIZE).unwrap().rect;
    let x = r.x + r.w * 0.4;
    s.pointer(1, x, r.cy());
    s.render(0.06);
    let Role::Slider { value, .. } = s.ui.hit(SIZE).unwrap().role else {
        panic!()
    };
    assert!((value - 14.4).abs() < 0.01);
    s.pointer(2, x, r.cy());
    s.render(1.);
    assert_eq!(s.ui.focus, Some(SIZE));
    assert_eq!(s.ui.step(SIZE, 1), Some(Action::Set(SIZE, 15.)));
}

#[test]
fn palette_is_transient_and_does_not_activate_the_underlying_row() {
    let mut s = panel(390.);
    click(&mut s, ACCENT);
    assert!(s.ui.hit(GLASS).is_none());
    s.pointer(1, 2., 2.);
    s.pointer(2, 2., 2.);
    s.render(1.);
    assert_eq!(s.ui.hit(GLASS).unwrap().role, Role::Toggle(true));
    assert!(s.ui.hit(OPTION).is_none());
    click(&mut s, ACCENT);
    click(&mut s, OPTION + 7);
    click(&mut s, CONTRAST);
    click(&mut s, APPLY);
    let data = s.components.moonrise.save.take().unwrap();
    let mut restored = panel(300.);
    assert!(restored.components.moonrise.restore(&data));
    assert!(!restored
        .components
        .moonrise
        .restore(&data.replace("Iris", "Unknown")));
    restored.render(1.);
    assert!(restored.ui.hit(ACCENT).unwrap().label.contains("Iris"));
    assert_eq!(restored.ui.hit(CONTRAST).unwrap().role, Role::Toggle(true));
    click(&mut restored, DEFAULT);
    click(&mut restored, APPLY);
    assert_eq!(restored.components.moonrise.save.as_deref(), Some(""));
}

#[test]
fn phone_and_desktop_layouts_settle_within_the_canvas() {
    for w in [300., 390., 400., 440., 560., 1280.] {
        let mut s = panel(w);
        s.set_os_reduce(true);
        for id in [MODE, MODE + 1, GLASS, CONTRAST, ACCENT, OPTION + 3, RESET] {
            click(&mut s, id);
            assert!(!s.render(1. / 60.));
            for h in &s.ui.hits {
                let r = h.rect;
                assert!(
                    r.x >= 0. && r.y >= 0. && r.right() <= w && r.bottom() <= s.layout.height,
                    "{h:?}"
                );
            }
        }
        s.show_keyboard(true);
        s.render(1.);
        assert!(s.ui.hit(ACCENT).is_none());
    }
}
