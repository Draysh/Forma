use forma_engine::{Action, Command, CommandMenu, Glyph};
use forma_studio::{commands::*, Studio};

fn setup(w: f32, h: f32) -> Studio {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_library(12);
    s.resize_viewport(w, h, 1.);
    s.components.library.viewport = Some((0., h));
    s.render(2.);
    s
}
#[test]
fn application_keys_survive_ranking_paging_and_empty_results() {
    let mut menu = CommandMenu::new(
        (0..7)
            .map(|i| Command::new(900 + i, format!("Track {i}"), Glyph::Play, "music"))
            .collect(),
    );
    assert_eq!(menu.match_count(), 7);
    menu.scroll(-2);
    assert_eq!(menu.selected().unwrap().key, 900);
    assert_eq!(menu.activate(10, Action::Activate(13)), None);
    assert_eq!(menu.activate(10, Action::Activate(15)), Some(906));
    menu.step(-1);
    assert_eq!(menu.selected().unwrap().key, 904);
    menu.query.replace("6 MUSIC");
    assert_eq!(menu.activate(10, Action::Activate(10)), Some(906));
    menu.query.replace("z");
    menu.step(-1);
    assert_eq!(menu.match_count(), 0);
    assert_eq!(menu.activate(10, Action::Activate(10)), None);
}
#[test]
fn results_jump_to_the_control_before_the_next_frame() {
    let mut s = setup(1120., 720.);
    for term in ["time picker", "Controls::time_picker", "ui.time_picker"] {
        s.toggle_commands();
        s.components.field(QUERY).unwrap().replace(term);
        s.submit_field(QUERY);
        assert!(!s.commands_open());
        assert_eq!(s.components.library.section, 4);
        assert!(s.scroll.unwrap() > 200.);
    }
    s.toggle_commands();
    s.components
        .field(QUERY)
        .unwrap()
        .replace("Canvas::progress_ring");
    s.submit_field(QUERY);
    assert!(!s.commands_open());
    assert_eq!(s.components.library.section, 7);
    s.toggle_commands();
    s.command_step(1);
    s.submit_field(QUERY);
    assert!(s.quiet.visible);
}
#[test]
fn modal_focus_and_target_sizes_survive_resizing_and_filtering() {
    for (w, h) in [
        (300., 640.),
        (390., 385.),
        (639., 1309.),
        (1120., 720.),
        (1120., 292.),
    ] {
        let mut s = setup(w, h);
        assert!(s.ui.hit(OPEN).is_some(), "missing trigger at {w}");
        s.ui.focus = Some(OPEN);
        s.toggle_commands();
        s.set_os_reduce(true);
        assert!(!s.render(2.));
        assert_eq!(s.ui.focus, Some(QUERY));
        let y = s.ui.hit(QUERY).unwrap().rect.y;
        for hit in &s.ui.hits {
            assert!((QUERY..QUERY + 9).contains(&hit.id));
            let b = hit.rect;
            assert!(
                b.x >= 0. && b.right() <= w && b.y >= 0. && b.bottom() <= h && b.h >= 40.,
                "{} {w} {h}",
                hit.label
            );
        }
        s.components
            .field(QUERY)
            .unwrap()
            .replace("no matches here");
        s.submit_field(QUERY);
        assert!(s.commands_open());
        assert!(!s.render(0.01));
        assert_eq!(s.ui.hit(QUERY).unwrap().rect.y, y);
        assert!(s.ui.hit(QUERY + 4).is_none());
        s.pointer(1, 1., 1.);
        s.pointer(2, 1., 1.);
        assert!(!s.commands_open());
        assert_eq!(s.ui.focus, Some(OPEN));
    }
}
#[test]
fn reverse_then_click_on_a_scrolled_page() {
    let mut s = setup(1080., 540.);
    s.components.library.viewport = Some((215., 540.));
    s.toggle_commands();
    s.render(2.);
    let start = s.ui.hit(QUERY).unwrap().rect.y;
    assert!(start > 215.);
    s.command_step(3);
    assert!(s.render(0.02));
    s.command_step(-2);
    assert!(s.render(0.02));
    assert!(!s.render(2.));
    let r = s.ui.hit(QUERY + 5).unwrap().rect;
    for phase in [1, 2] {
        s.pointer(phase, r.cx(), r.cy())
    }
    assert!(s.quiet.visible);
    assert!(!s.commands_open());
}
