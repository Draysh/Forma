use forma_engine::{
    rect, Action, Align, Canvas, ControlState::*, Controls, Density, Draft, Fonts, Overlays, Role,
    ScrollArea, Shortcut, Surface, Track::*,
};

#[test]
fn tracks_align_and_shrink() {
    let box_ = rect(5., 10., 300., 120.);
    let [[a, b, c], [_, _, d]] = box_.grid(
        10.,
        [Fixed(30.), Flex(1.)],
        [Fixed(40.), Flex(1.), Flex(2.)],
    );
    assert_eq!(a, rect(5., 10., 40., 30.));
    assert_eq!(b.w, 80.);
    assert_eq!(c.w, 160.);
    assert_eq!(d.bottom(), box_.bottom());
    assert_eq!(
        d.aligned(20., 40., Align::End, Align::Center),
        rect(285., 70., 20., 40.)
    );
    let [a, b, c] = box_.row(0., [Fixed(300.), Fixed(300.), Flex(1.)]);
    assert_eq!((a.w, b.w, c.w), (150., 150., 0.));
    assert!(Density::Compact.height() < Density::Spacious.height());
}
#[test]
fn uncommitted_edits_survive_model_updates() {
    let mut draft = Draft::new("one");
    draft.refresh("two");
    assert_eq!(draft.value, "two");
    draft.value = "typing";
    draft.refresh("incoming");
    assert_eq!(draft.value, "typing");
    draft.revert();
    assert_eq!(draft.value, "incoming");
    draft.value = "accepted";
    draft.accept();
    assert!(!draft.dirty());
}
#[test]
fn state_blocks_capture_and_shortcuts_and_tab_can_leave() {
    let mut ui = Controls::default();
    let r = rect(1., 1., 100., 40.);
    let hot = Shortcut {
        key: 's',
        primary: true,
        shift: false,
    };
    for state in [Disabled, Loading, ReadOnly] {
        ui.begin(0.);
        ui.register(2, r, "Test", Role::Button);
        ui.key(2, true);
        ui.pointer(1, 10., 10.);
        ui.begin(0.);
        ui.with_state(state, |ui| ui.register(2, r, "Test", Role::Button));
        assert_eq!(ui.key(2, false), None);
        assert_eq!(ui.pointer(2, 10., 10.), None);
        assert_eq!(ui.shortcut_action(hot, &[(hot, 2)]), None);
        assert!(!ui.tab_within(false));
    }
    ui.with_state(Destructive, |ui| ui.register(3, r, "Forget", Role::Button));
    ui.with_state(Invalid, |ui| ui.register(4, r, "Name", Role::Text));
    assert!(ui.tab_within(false));
    assert_eq!(
        ui.shortcut_action(hot, &[(hot, 3)]),
        Some(Action::Activate(3))
    );
    assert!(ui.tab_within(false));
    assert_eq!(ui.shortcut_action(hot, &[(hot, 3)]), None);
    assert!(!ui.tab_within(false));
    ui.tab(false);
    assert_eq!(ui.focus, Some(3));
}
#[test]
fn nested_overlay_restore_and_placement() {
    let mut ui = Controls::default();
    let mut scope = Overlays::default();
    ui.focus = Some(1);
    scope.open(&mut ui, 2, 3);
    scope.open(&mut ui, 4, 5);
    assert_eq!(ui.focus, Some(5));
    scope.close(&mut ui);
    assert_eq!(ui.focus, Some(3));
    scope.close(&mut ui);
    assert_eq!(ui.focus, Some(1));
    let popup = Overlays::place(
        rect(0., 0., 160., 120.),
        rect(128., 90., 30., 18.),
        120.,
        80.,
        5.,
    );
    assert_eq!(popup, rect(40., 5., 120., 80.));
}
#[test]
fn scrolling_clips_pixels_and_input_and_returns_residual() {
    let mut scroll = ScrollArea::default();
    let mut ui = Controls::default();
    let mut surface = Surface::new(300, 300).unwrap();
    let mut p = Canvas {
        pixels: &mut surface,
        fonts: &Fonts::default(),
        scale: 1.25,
    };
    let area = rect(40., 40., 120., 80.);
    let paint = |scroll: &mut ScrollArea, ui: &mut Controls, p: &mut Canvas| {
        ui.begin(1.);
        scroll.show(ui, p, area, 200., |ui, p, body| {
            p.round(body, 0., 0xffffff);
            ui.register(5, rect(4., body.y + 154., 108., 35.), "last", Role::Button);
        });
    };
    paint(&mut scroll, &mut ui, &mut p);
    assert_eq!(ui.hit(5).unwrap().rect.h, 0.);
    assert_eq!(p.pixels.pixel(51, 49).unwrap().alpha(), 0);
    assert_eq!(p.pixels.pixel(51, 52).unwrap().alpha(), 255);
    assert_eq!(scroll.scroll(145.), 25.);
    ui.reduced = true;
    paint(&mut scroll, &mut ui, &mut p);
    assert_eq!(scroll.offset(), 120.);
    assert_eq!(ui.hit(5).unwrap().rect.y, 74.);
    assert_eq!(scroll.scroll(-130.), -10.);
    paint(&mut scroll, &mut ui, &mut p);
    ui.focus = Some(5);
    paint(&mut scroll, &mut ui, &mut p);
    assert_eq!(ui.hit(5).unwrap().rect.h, 35.);
    assert!(scroll.pointer(1, 158., 41.));
    assert!(scroll.pointer(2, 158., 41.));
    assert_eq!(scroll.offset(), 0.);
}

#[test]
fn pointer_hands_keys_to_the_range_and_retires_the_previous_press() {
    let mut ui = Controls::default();
    let bounds = rect(0., 0., 126., 36.);
    ui.register(1, rect(0., 50., 126., 36.), "Play", Role::Button);
    ui.register(
        2,
        bounds,
        "Level",
        Role::Slider {
            min: 0.,
            max: 100.,
            value: 50.,
        },
    );
    ui.focus = Some(1);
    ui.key(1, true);
    ui.pointer(1, 63., 18.);
    assert_eq!(ui.focus, Some(2));
    assert_eq!(ui.pointer(2, 63., 18.), Some(Action::Set(2, 50.)));
    assert_eq!(ui.key(1, false), None);
    assert_eq!(ui.step(ui.focus.unwrap(), 1), Some(Action::Set(2, 51.)));
    assert_eq!(ui.step(2, -100000), Some(Action::Set(2, 0.)));
    assert_eq!(ui.step(2, 100000), Some(Action::Set(2, 100.)));

    ui.tab(true);
    ui.key(1, true);
    ui.key(1, true);
    assert!(ui.pressed(1));
    ui.tab(false);
    assert!(!ui.pressed(1));
    assert_eq!(ui.key(1, false), None);
    ui.pointer(1, 63., 18.);
    ui.pointer(3, 64., 18.);
    assert_eq!(ui.pointer(2, 80., 18.), None);
}
