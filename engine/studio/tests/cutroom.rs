use forma_engine::{Action::*, Role};
use forma_studio::{
    commands::QUERY,
    reel::{self, cutroom::*},
    Studio,
};

fn setup(width: f32) -> Studio {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_cutroom();
    s.resize_viewport(width, 740., 1.);
    s.components.library.viewport = Some((0., 740.));
    s.render(2.);
    s
}
fn click(s: &mut Studio, id: u32) {
    let h = s.ui.hit(id).expect("missing action");
    assert!(h.state.enabled());
    let r = h.rect;
    s.pointer(1, r.cx(), r.cy());
    s.pointer(2, r.cx(), r.cy());
    s.render(0.1);
}

#[test]
fn scoped_clip_actions_leave_the_active_edit_alone_and_return_focus() {
    let mut s = setup(1280.);
    s.apply(Set(reel::GAIN, 55.));
    let r = s.ui.hit(reel::CLIP + 1).unwrap().rect;
    assert!(s.context(r.cx(), r.cy()));
    s.render(0.2);
    assert_eq!(s.ui.focus, Some(OPEN));
    assert_eq!(s.ui.hits.len(), 4);
    assert_eq!(s.ui.description(SAVE), Some("After Dark"));
    assert!(!s.reel_key('s', false, false));
    click(&mut s, SAVE);
    assert_eq!(s.reel.current, 0);
    assert_eq!(s.ui.focus, Some(MORE + 1));
    click(&mut s, reel::SAVED);
    assert!(s.ui.hit(reel::CLIP).is_none());
    click(&mut s, MORE + 1);
    click(&mut s, REPLAY);
    assert!(s.reel.transport.playing);
    assert_eq!(s.reel.current, 1);
    click(&mut s, MORE + 1);
    s.cancel();
    s.render(1.);
    assert_eq!(s.ui.focus, Some(MORE + 1));
    assert!(!s.reel.transport.playing);
    click(&mut s, MORE + 1);
    click(&mut s, SAVE);
    assert_eq!(s.ui.focus, Some(reel::SAVED));
    click(&mut s, reel::SAVED);
    click(&mut s, reel::CLIP);
    assert_eq!(s.reel.track(0).gain, 55);
    click(&mut s, reel::UNDO);
    assert_eq!(s.reel.track(0).gain, 100);
}

#[test]
fn search_reveals_remote_clip_and_does_not_leave_filters_or_shortcuts_stuck() {
    let mut s = setup(390.);
    click(&mut s, reel::SAVED);
    for term in [
        "Daybreak 512",
        "Show grid",
        "Show timecode",
        "Star clip",
        "Export mix as WAV",
    ] {
        s.toggle_commands();
        s.components.field(QUERY).unwrap().replace(term);
        s.render(2.);
        s.submit_field(QUERY);
        assert!(!s.commands_open());
        s.render(2.);
    }
    assert_eq!(s.reel.current, reel::COUNT - 1);
    assert_eq!(s.ui.hit(reel::LAST_CLIP).unwrap().role, Role::Choice(true));
    assert_eq!(s.ui.hit(FAVORITE).unwrap().role, Role::Choice(true));
    let (name, bytes) = s.reel.output.take().unwrap();
    assert_eq!(name, "Daybreak 512 mix.wav");
    assert_eq!(&bytes[..4], b"RIFF");
    click(&mut s, MONITOR);
    for id in [CLOCK, GUIDES] {
        assert_eq!(s.ui.hit(id).unwrap().role, Role::Toggle(true))
    }
    click(&mut s, ASPECT + 2);
    click(&mut s, RESET);
    assert_eq!(s.ui.hit(GUIDES).unwrap().role, Role::Toggle(false));
    assert_eq!(s.ui.hit(ASPECT).unwrap().role, Role::Choice(true));
    s.show_reel();
    s.render(2.);
    assert!(!s.reel.room.visible);
    assert!(s.ui.hit(reel::GRID).is_some());
}

#[test]
fn phone_tablet_and_wide_workspace_keep_every_track_and_action_in_bounds() {
    let mut s = setup(300.);
    s.set_os_reduce(true);
    for (w, h) in [
        (300., 600.),
        (390., 844.),
        (759., 1000.),
        (760., 600.),
        (940., 1024.),
        (1030., 720.),
        (1450., 950.),
    ] {
        s.set_design_choice(0, 2);
        s.set_design_choice(1, 2);
        s.resize_viewport(w, h, 1.25);
        s.components.library.viewport = Some((0., h));
        for mode in [FILES, MONITOR, INDEX] {
            s.apply(Activate(mode));
            s.render(2.);
            assert!(s.ui.hit(reel::SHIFT + 1).is_some());
            for hit in &s.ui.hits {
                let b = hit.rect;
                assert!(
                    b.x >= 0.
                        && b.right() <= w + 0.1
                        && b.y >= 0.
                        && b.bottom() <= s.layout.height + 0.1,
                    "{} {w} {b:?} {}",
                    hit.label,
                    s.layout.height
                );
                assert_eq!(s.ui.hits.iter().filter(|h| h.id == hit.id).count(), 1);
            }
            if mode == FILES {
                click(&mut s, MORE + 3);
                for hit in &s.ui.hits {
                    assert!(hit.rect.bottom() <= h, "{w} {}", hit.label)
                }
                s.cancel();
            }
        }
        click(&mut s, reel::MORE);
        assert!(s.ui.hit(reel::PAN).is_some());
        click(&mut s, reel::LESS);
    }
}

fn drag(s: &mut Studio, id: u32, x: f32, y: f32, phase: u8) {
    let b = s.ui.hit(id).unwrap().rect;
    s.pointer(1, b.cx(), b.cy());
    s.pointer(0, x, y);
    s.render(0.1);
    s.pointer(phase, x, y);
    s.render(0.1);
}

#[test]
fn dock_resize_drop_cancel_and_restore_across_sizes() {
    let mut s = setup(1280.);
    let default = s.reel.room.snapshot();
    let b = s.ui.hit(GRIP).unwrap().rect;
    drag(&mut s, GRIP, b.cx() + 40., b.cy(), 2);
    let b = s.ui.hit(GRIP + 1).unwrap().rect;
    drag(&mut s, GRIP + 1, b.cx() - 20., b.cy(), 2);
    assert_eq!(s.reel.room.panels.dock.state().widths, [296., 276.]);
    let b = s.ui.hit(MONITOR).unwrap().rect;
    drag(&mut s, INDEX, b.cx(), b.cy(), 3);
    assert_eq!(s.reel.room.panels.dock.side(INDEX), Some(0));
    drag(&mut s, INDEX, b.cx(), b.cy(), 2);
    assert_eq!(s.reel.room.panels.dock.side(INDEX), Some(1));
    click(&mut s, 802);
    assert!(s.reel_key('[', false, false));
    s.render(1.);
    assert!(s.ui.hit(GRIP).is_none());
    let snapshot = s.reel.room.snapshot();
    click(&mut s, RESTORE);
    assert_eq!(default, s.reel.room.snapshot());
    assert!(!s.reel.room.restore(&snapshot.replace("680", "681")));
    assert!(!s
        .reel
        .room
        .restore(&snapshot.replace("version\":1", "version\":2")));
    assert_eq!(default, s.reel.room.snapshot());
    assert!(s.reel.room.restore(&snapshot));
    s.resize_viewport(390., 740., 1.);
    s.render(1.);
    click(&mut s, MONITOR);
    assert_eq!(s.reel.room.snapshot(), snapshot);
    s.resize_viewport(1280., 740., 1.);
    s.render(1.);
    assert!(s.ui.hit(GRIP).is_none());
    assert!(s.ui.hit(803).unwrap().rect.x > 800.);
    s.toggle_commands();
    s.components
        .field(QUERY)
        .unwrap()
        .replace("Move Files to the left");
    s.render(1.);
    s.submit_field(QUERY);
    s.render(1.);
    assert_eq!(s.reel.room.panels.dock.side(INDEX), Some(0));
    assert!(s.ui.hit(803).unwrap().rect.x < 400.);
}

#[test]
fn file_navigation_filter_sort_and_drop_preserve_identity() {
    let mut s = setup(1280.);
    assert!(s.reel_key('b', false, false));
    s.render(1.);
    click(&mut s, 20000);
    assert!(s.ui.hit(21008).is_some());
    click(&mut s, FIND);
    assert_eq!(s.ui.focus, Some(FIND));
    assert!(!s.reel_key('s', false, false));
    s.components.file_filter.replace("Stillwater 512");
    s.render(1.);
    assert!(!s.ui.hit(20002).unwrap().state.enabled());
    assert!(s.ui.hit(25090).is_some());
    s.submit_field(FIND);
    assert_eq!(s.reel.current, 4090);
    s.render(1.);
    click(&mut s, 805);
    click(&mut s, 802);
    assert!(s.ui.hits.iter().filter(|h| h.id >= 21000).count() < 12);
    s.ui.focus = Some(21000);
    assert!(s.reel_key('⇥', false, false));
    s.render(1.);
    assert_eq!(s.ui.focus, Some(25095));
    assert!(s.ui.hit(25095).is_some());
    assert!(s.reel_key('⇤', false, false));
    s.render(1.);
    assert!(s.ui.hit(21000).is_some());
    click(&mut s, 804);
    assert!(s.ui.hit(25095).unwrap().rect.y < s.ui.hit(25094).unwrap().rect.y);
    let b = s.ui.hit(reel::VIDEO).unwrap().rect;
    drag(&mut s, 25095, b.cx(), b.cy(), 3);
    assert_eq!(s.reel.current, 4090);
    drag(&mut s, 25095, b.cx(), b.cy(), 2);
    assert_eq!(s.reel.current, 4095);
    click(&mut s, FILES);
    let src =
        s.ui.hits
            .iter()
            .find(|h| (reel::CLIP..reel::LAST_CLIP).contains(&h.id))
            .unwrap()
            .id;
    drag(&mut s, src, b.cx(), b.cy(), 2);
    assert_eq!(s.reel.current, src - reel::CLIP);
}

#[test]
fn mixer_keeps_all_eight_lanes_reachable_and_preserves_the_edit() {
    let mut s = setup(1280.);
    s.set_os_reduce(true);
    s.apply(Set(reel::GAIN, 73.456));
    click(&mut s, MIXER);
    assert_eq!(s.reel.precise_track(0).gain, 73.456);
    assert_eq!(s.ui.step(reel::GAIN, 1), Some(Set(reel::GAIN, 74.456)));
    assert_eq!(
        s.ui.step(reel::GAIN, i32::from(s.ui.page_steps(reel::GAIN))),
        Some(Set(reel::GAIN, 83.456))
    );
    assert!(s.ui.hit(reel::CHANNELS).is_none());
    click(&mut s, reel::MORE);
    for w in [300., 390., 396., 397., 500., 759., 760., 1030., 1450.] {
        s.resize_viewport(w, 600., 1.25);
        s.render(0.1);
        for i in 0..8 {
            let mute = s.ui.hit(reel::MUTE + i).unwrap().rect;
            let gain = s.ui.hit(reel::GAIN + i).unwrap().rect;
            let solo = s.ui.hit(reel::SOLO + i).unwrap().rect;
            let wave = s.ui.hit(reel::SHIFT + i).unwrap().rect;
            assert_eq!(wave.h, 40.);
            assert_eq!(wave.cy(), mute.cy());
            assert!(mute.right() <= gain.x && gain.right() < solo.x && solo.right() <= wave.x);
            if w >= 397. {
                assert_eq!(gain.w, 118.)
            }
        }
        for h in &s.ui.hits {
            let r = h.rect;
            assert!(
                r.x >= 0.
                    && r.right() <= w + 0.1
                    && r.y >= 0.
                    && r.bottom() <= s.layout.height + 0.1,
                "{w} {} {r:?}",
                h.label
            );
            assert_eq!(s.ui.hits.iter().filter(|x| x.id == h.id).count(), 1);
        }
    }
    click(&mut s, reel::MUTE);
    assert!(s.reel.precise_track(0).muted);
    assert!(s.reel_key('m', false, false));
    s.render(0.1);
    assert!(s.ui.hit(reel::CHANNELS).is_some());
    click(&mut s, reel::UNDO);
    assert_eq!(s.reel.precise_track(0).gain, 73.456);
    assert!(!s.reel.precise_track(0).muted);
}

#[test]
fn mixer_drag_wheel_and_keyboard_make_distinct_undo_steps() {
    let mut s = setup(1280.);
    click(&mut s, MIXER);
    let id = reel::GAIN + 7;
    let r = s.ui.hit(id).unwrap().rect;
    let g = |s: &Studio| s.reel.precise_track(7).gain;
    s.pointer(1, r.x, r.cy());
    assert_eq!(g(&s), 0.);
    s.pointer(0, r.right(), r.cy());
    assert_eq!(g(&s), 200.);
    let x = r.x + r.w * 0.36728;
    s.pointer(2, x, r.cy());
    assert!((g(&s) - 73.456).abs() < 0.0001);
    s.render(0.1);
    click(&mut s, reel::UNDO);
    assert_eq!(g(&s), 100.);
    assert_eq!(s.scroll_layers(r.x, r.cy() - 20., 50.), 50.);
    for now in [1., 1.1, 1.2, 1.6] {
        s.sync_clock(now);
        assert_eq!(s.scroll_layers(r.cx(), r.cy(), 80.), 0.);
    }
    assert_eq!(g(&s), 96.);
    s.render(0.1);
    click(&mut s, reel::UNDO);
    assert_eq!(g(&s), 97.);
    click(&mut s, reel::UNDO);
    assert_eq!(g(&s), 100.);
    s.apply(s.ui.step(id, 1).unwrap());
    assert_eq!(g(&s), 101.);
    s.pointer(1, r.cx() + 2., r.cy());
    s.pointer(2, r.cx() + 2., r.cy());
    assert_eq!(g(&s), 100.);
}

#[test]
fn undo_during_a_gain_drag_ignores_the_late_release() {
    let mut s = setup(1280.);
    click(&mut s, MIXER);
    let r = s.ui.hit(reel::GAIN).unwrap().rect;
    s.pointer(1, r.x, r.cy());
    assert_eq!(s.reel.precise_track(0).gain, 0.);
    assert!(s.reel_key('z', true, false));
    s.pointer(0, r.right(), r.cy());
    s.pointer(2, r.right(), r.cy());
    assert_eq!(s.reel.precise_track(0).gain, 100.);
}

#[test]
fn export_menu_preserves_focus_edits_and_integrity_at_every_width() {
    let mut s = setup(1280.);
    click(&mut s, MIXER);
    click(&mut s, INSPECT);
    assert!(s.reel.room.inspecting);
    let mix = s.reel.pcm();
    for width in [300., 390., 759., 760., 1280., 2048.] {
        s.resize_viewport(width, 600., 1.25);
        s.components.library.viewport = Some((0., 600.));
        s.render(0.1);
        for h in &s.ui.hits {
            let r = h.rect;
            assert!(
                r.x >= 0.
                    && r.y >= 0.
                    && r.right() <= width + 0.1
                    && r.bottom() <= s.layout.height + 0.1,
                "{width} {} {r:?}",
                h.label
            );
        }
        click(&mut s, LEVEL);
        assert_eq!(s.ui.hits.len(), 3);
        assert_eq!(s.ui.focus, Some(FIRST_LEVEL));
        assert!(!s.reel_key('e', false, false));
        for h in &s.ui.hits {
            let r = h.rect;
            assert!(
                r.x >= 0. && r.right() <= width && r.y >= 0. && r.bottom() <= 600.,
                "{width} {} {r:?}",
                h.label
            );
        }
        s.cancel();
        s.render(0.1);
        assert_eq!(s.ui.focus, Some(LEVEL));
    }
    s.ui.focus = Some(BITS);
    assert!(s.reel_key('→', false, false));
    s.render(0.1);
    assert_eq!(s.ui.focus, Some(BITS + 1));
    s.ui.focus = Some(LEVEL);
    assert!(s.reel_key('↓', false, false));
    s.render(0.1);
    assert_eq!(s.ui.focus, Some(FIRST_LEVEL));
    click(&mut s, FIRST_LEVEL + 2);
    click(&mut s, reel::EXPORT);
    let (_, bytes) = s.reel.output.take().unwrap();
    assert_eq!(bytes.len(), 44 + 3 * mix.len());
    assert_eq!(&bytes[32..36], &[3, 0, 24, 0]);
    assert_eq!(u32::from_le_bytes(bytes[28..32].try_into().unwrap()), 72000);
    let peak = bytes[44..]
        .chunks_exact(3)
        .map(|b| (i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8).abs())
        .max()
        .unwrap();
    assert!((peak as f32 / 8388607. - 10_f32.powf(-0.3)).abs() < 1e-6);
    assert!(std::sync::Arc::ptr_eq(&mix, &s.reel.pcm()));
    for i in 0..8 {
        s.apply(Activate(reel::MUTE + i));
    }
    s.render(0.1);
    assert!(!s.ui.hit(reel::EXPORT).unwrap().state.enabled());
    assert!(s.ui.description(reel::EXPORT).unwrap().contains("Silent"));
    s.apply(Activate(reel::EXPORT));
    assert!(s.reel.output.is_none());
    click(&mut s, DEFAULTS);
    click(&mut s, reel::EXPORT);
    let (_, bytes) = s.reel.output.take().unwrap();
    assert_eq!(&bytes[32..36], &[2, 0, 16, 0]);
    assert!(bytes[44..].iter().all(|v| *v == 0));
    click(&mut s, INSPECT);
    assert!(!s.reel.room.inspecting && s.reel.room.mixer);
}

#[test]
fn gallery_browsing_preserves_the_active_edit_and_keeps_stable_ranges() {
    let mut s = setup(1280.);
    s.apply(Set(reel::GAIN, 55.));
    s.apply(Set(reel::SEEK, 78.));
    s.render(0.1);
    click(&mut s, GALLERY);
    let b = s.ui.hit(reel::CLIP + 3).unwrap().rect;
    for x in [b.x + 2., b.cx(), b.right() - 2.] {
        s.pointer(0, x, b.cy());
        s.render(0.05);
        assert!(s.reel.tracks_hover(reel::CLIP + 3));
        assert_eq!(s.reel.transport.frame(), 78);
        assert_eq!(s.reel.current, 0);
    }
    click(&mut s, PICK + 6);
    click(&mut s, reel::FORWARD);
    s.reel.modifiers(true, false);
    click(&mut s, reel::CLIP + 10);
    s.reel.modifiers(false, false);
    assert_eq!(
        s.reel
            .room
            .gallery
            .selected()
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![6, 7, 8, 9, 10]
    );
    click(&mut s, BULK);
    click(&mut s, STARRED);
    assert!(s.ui.hit(reel::CLIP + 5).is_none());
    click(&mut s, PICK + 6);
    click(&mut s, CARD_STAR + 6);
    assert!(s.reel.room.gallery.selected().is_empty());
    assert!(s.ui.hit(reel::CLIP + 6).is_none());
    click(&mut s, MORE + 8);
    click(&mut s, SAVE);
    assert!(s.ui.hit(reel::CLIP + 8).is_none());
    assert_eq!(s.reel.current, 0);
    click(&mut s, MORE + 9);
    click(&mut s, REPLAY);
    assert_eq!(s.reel.current, 9);
    assert!(s.reel.transport.playing);
    assert!(!s.reel.room.gallery.visible);
    assert!(s.reel_key('v', false, false));
    s.render(0.2);
    assert!(!s.reel.transport.playing);
    click(&mut s, ALL_CLIPS);
    click(&mut s, reel::CLIP);
    assert_eq!(s.reel.track(0).gain, 55);
}

#[test]
fn gallery_search_selection_and_empty_results_at_small_sizes() {
    for width in [300., 390., 760., 1280.] {
        let mut s = setup(width);
        assert!(s.reel_key('v', false, false));
        s.render(0.1);
        click(&mut s, STARRED);
        assert!(s.ui.hit(reel::CLIP).is_none());
        assert_eq!(s.ui.hit(SHOW_ALL).unwrap().role, Role::Button);
        assert_eq!(s.ui.hit(ALL_CLIPS).unwrap().role, Role::Choice(false));
        for h in &s.ui.hits {
            assert_eq!(s.ui.hits.iter().filter(|other| other.id == h.id).count(), 1);
        }
        click(&mut s, SHOW_ALL);
        s.ui.focus = Some(reel::CLIP);
        assert!(s.reel_key(' ', false, false));
        s.render(0.1);
        assert!(s.ui.hit(BULK).is_some());
        s.cancel();
        s.render(0.1);
        assert!(s.ui.hit(BULK).is_none());
        click(&mut s, SEARCH_CLIPS);
        assert_eq!(s.ui.focus, Some(SEARCH_CLIPS));
        assert!(!s.reel_key('v', false, false));
        s.components.gallery_filter.replace("Stillwater 512");
        s.render(0.1);
        assert!(s.ui.hit(reel::CLIP + 4090).is_some());
        assert!(s.ui.hit(reel::CLIP).is_none());
        s.submit_field(SEARCH_CLIPS);
        assert_eq!(s.reel.current, 4090);
        assert_eq!(s.components.file_filter.value(), "");
        assert!(!s.reel.room.gallery.visible);
    }
}

#[test]
fn shell_settings_and_scene_search_work_across_breakpoints() {
    for width in [300., 390., 760., 1080., 1124., 1280., 1480.] {
        let mut s = setup(width);
        assert!(s.reel_key('v', false, false));
        s.render(0.1);
        click(&mut s, PREFERENCES);
        for h in &s.ui.hits {
            let b = h.rect;
            assert!(
                b.x >= 0.
                    && b.y >= 0.
                    && b.right() <= width + 0.1
                    && b.bottom() <= s.layout.height + 0.1,
                "{width}: {} {b:?}",
                h.id
            );
            assert_eq!(s.ui.hits.iter().filter(|other| other.id == h.id).count(), 1);
        }
        for id in [SCRUB, DURATION, CORNERS, GUIDES, CLOCK] {
            let Role::Toggle(on) = s.ui.hit(id).unwrap().role else {
                panic!()
            };
            click(&mut s, id);
            assert_eq!(s.ui.hit(id).unwrap().role, Role::Toggle(!on));
        }
        click(&mut s, SIZE + 1);
        s.cancel();
        s.render(0.1);
        assert!(!s.reel.room.gallery.settings_open());
        if s.ui.hit(SCENES).is_none() {
            click(&mut s, PREFERENCES);
        }
        click(&mut s, SCENES + 1);
        assert!(s.ui.hit(reel::CLIP).is_none());
        for i in 0..8 {
            assert!(s.ui.hit(reel::CLIP + 1 + i * 4).is_some());
        }
        assert!(s.reel_key('f', true, false));
        assert_eq!(s.ui.focus, Some(SEARCH_CLIPS));
        s.components.gallery_filter.replace("Ember Bay 512");
        s.render(0.1);
        assert!(s.ui.hit(reel::CLIP + 4093).is_some());
        s.submit_field(SEARCH_CLIPS);
        assert_eq!(s.reel.current, 4093);
        assert!(!s.reel.room.gallery.visible);
        s.render(0.1);
        click(&mut s, GALLERY);
        click(&mut s, PREFERENCES);
        assert_eq!(s.ui.hit(SCRUB).unwrap().role, Role::Toggle(false));
    }
}

#[test]
fn three_or_more_columns_at_desktop_sizes_even_with_large_thumbnails() {
    for w in [
        300., 304., 390., 540., 608., 760., 900., 1080., 1124., 1280., 1920.,
    ] {
        let mut s = setup(w);
        click(&mut s, GALLERY);
        for large in [false, true] {
            if large && w < 608. {
                assert!(s.ui.hit(reel::CLIP + 23).is_some());
                click(&mut s, reel::FORWARD);
                assert!(s.ui.hit(reel::CLIP + 24).is_some());
                break;
            }
            if large {
                click(&mut s, PREFERENCES);
                click(&mut s, SIZE + 1);
                s.cancel();
                s.render(0.1);
            }
            let r = s.ui.hit(reel::CLIP).unwrap().rect;
            let third = s.ui.hit(reel::CLIP + 2).unwrap().rect;
            assert_eq!(r.y, third.y, "{w} large={large}");
            assert!(third.right() <= w);
            for i in 0..8 {
                let b = s.ui.hit(reel::CLIP + i).unwrap().rect;
                assert!(b.bottom() <= s.layout.height);
            }
        }
    }
}

#[test]
fn cinema_shares_the_full_frame_keeps_playing_on_blur_and_restores_docks() {
    for (w, h) in [
        (300., 600.),
        (900., 600.),
        (1030., 720.),
        (1280., 720.),
        (1280., 900.),
        (1920., 1080.),
    ] {
        let mut s = setup(w);
        s.resize_viewport(w, h, 1.);
        s.render(0.1);
        let before = s.ui.hit(reel::VIDEO).unwrap().rect;
        let dock = s.reel.room.snapshot();
        if s.ui.hit(GRIP).is_some() {
            assert!(before.w + 0.1 >= before.h * 16. / 9.);
        }
        s.apply(Set(reel::SEEK, 78.));
        assert!(s.reel_key('c', false, false));
        s.render(0.2);
        let r = s.ui.hit(reel::VIDEO).unwrap().rect;
        assert!((r.w / r.h - 16. / 9.).abs() < 0.01);
        assert!(r.w >= before.w.min(before.h * 16. / 9.) - 0.1);
        assert_eq!(s.reel.transport.frame(), 78);
        assert!(!s.reel_key('x', false, false));
        assert!(s.ui.hit(reel::CUT).is_none());
        assert!(s.ui.hit(GRIP).is_none());
        click(&mut s, reel::PLAY);
        s.focus_lost();
        s.render(0.1);
        assert!(s.reel.room.cinema && s.reel.transport.playing);
        s.cancel();
        s.render(0.2);
        assert!(!s.reel.room.cinema && s.reel.transport.playing);
        let after = s.ui.hit(reel::VIDEO).unwrap().rect;
        assert_eq!((after.w, after.h), (before.w, before.h));
        assert_eq!(s.reel.room.snapshot(), dock);
    }
}

#[test]
fn unstar_confirmation_is_modal_and_undo_preserves_mixed_selections() {
    for w in [300., 900., 1280.] {
        let mut s = setup(w);
        click(&mut s, GALLERY);
        click(&mut s, CARD_STAR);
        for i in 0..3 {
            click(&mut s, PICK + i);
        }
        click(&mut s, BULK);
        assert_eq!(s.ui.description(UNDO_STARS), Some("2 clips starred"));
        click(&mut s, UNDO_STARS);
        for i in 0..3 {
            assert_eq!(s.ui.hit(CARD_STAR + i).unwrap().role, Role::Choice(i == 0));
            click(&mut s, PICK + i);
        }
        click(&mut s, BULK);
        click(&mut s, STARRED);
        for i in 0..3 {
            click(&mut s, PICK + i);
        }
        click(&mut s, BULK);
        assert_eq!(s.ui.hits.len(), 2);
        assert_eq!(s.ui.focus, Some(KEEP_STARS));
        assert!(!s.reel_key('v', false, false));
        click(&mut s, KEEP_STARS);
        assert_eq!(s.reel.room.gallery.selected().len(), 3);
        click(&mut s, BULK);
        click(&mut s, REMOVE_STARS);
        assert!(s.ui.hit(reel::CLIP).is_none());
        click(&mut s, UNDO_STARS);
        for i in 0..3 {
            assert!(s.ui.hit(reel::CLIP + i).is_some());
        }
        assert!(s.ui.hit(UNDO_STARS).is_none());
    }
}

#[test]
fn compact_favorite_has_its_own_stable_target_below_the_picture() {
    for w in [300., 304., 390., 500.] {
        let mut s = setup(w);
        click(&mut s, GALLERY);
        let card = s.ui.hit(reel::CLIP).unwrap().rect;
        let star = s.ui.hit(CARD_STAR).unwrap().rect;
        let menu = s.ui.hit(MORE).unwrap().rect;
        assert!(star.y >= card.bottom() && star.right() <= menu.x);
        assert!(star.w >= 24. && star.h >= 24.);
        for selected in [true, false] {
            click(&mut s, CARD_STAR);
            let hit = s.ui.hit(CARD_STAR).unwrap();
            assert_eq!(hit.role, Role::Choice(selected));
            assert_eq!((star.cx(), star.cy()), (hit.rect.cx(), hit.rect.cy()));
            assert!(s.reel.room.gallery.visible);
        }
    }
}
