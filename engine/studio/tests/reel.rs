use forma_engine::{Action::*, ControlState, Role};
use forma_studio::{reel::*, Studio};
fn setup() -> Studio {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_reel();
    s.resize_viewport(1120., 720., 1.);
    assert!(!s.render(1.));
    s
}
fn click(s: &mut Studio, id: u32) {
    let h = s.ui.hit(id).unwrap();
    assert!(h.state.enabled(), "{id} disabled");
    let r = h.rect;
    s.pointer(1, r.cx(), r.cy());
    s.pointer(2, r.cx(), r.cy());
    s.render(0.1);
}
#[test]
fn virtual_paging_bulk_selection_and_per_clip_history() {
    let mut s = setup();
    assert_eq!(s.ui.hits.iter().filter(|h| h.id >= CLIP).count(), 4);
    s.apply(Set(GAIN, 43.));
    click(&mut s, FORWARD);
    assert!(s.ui.hit(CLIP).is_none());
    s.reel.modifiers(true, false);
    click(&mut s, CLIP + 5);
    s.reel.modifiers(false, false);
    assert_eq!(s.reel.grid.selected().len(), 6);
    assert_eq!(s.reel.current, 5);
    assert_eq!(s.reel.track(0).gain, 100);
    click(&mut s, STAR);
    click(&mut s, SAVED);
    assert!(s.ui.hit(CLIP + 6).is_none());
    click(&mut s, BACK);
    click(&mut s, CLIP);
    assert_eq!(s.reel.track(0).gain, 43);
    click(&mut s, UNDO);
    assert_eq!(s.reel.track(0).gain, 100);
}
#[test]
fn exact_pointer_drag_one_undo_cut_skip_and_zoom() {
    let mut s = setup();
    let r = s.ui.hit(SEEK).unwrap().rect;
    s.pointer(1, r.x, r.bottom() - 11.);
    for i in 1..=4 {
        s.pointer(0, r.x + r.w * i as f32 / 16., r.bottom());
        s.render(0.015);
    }
    s.pointer(2, r.x + r.w / 4., r.bottom());
    s.render(0.1);
    assert_eq!(s.reel.sequence().span(), 72..288);
    click(&mut s, UNDO);
    assert_eq!(s.reel.sequence().span(), 0..288);
    assert_eq!(s.ui.hit(UNDO).unwrap().state, ControlState::Disabled);
    for i in [120, 160] {
        s.apply(Set(SEEK, i as f32));
        s.apply(Activate(SPLIT))
    }
    s.apply(Set(SEEK, 130.));
    s.apply(Activate(CUT));
    assert_eq!(s.reel.transport.frame(), 160);
    assert_eq!(s.reel.sequence().len(), 248);
    s.apply(Set(SEEK, 159.));
    assert_eq!(s.reel.transport.frame(), 119);
    s.apply(Activate(NEXT));
    assert_eq!(s.reel.transport.frame(), 160);
    click(&mut s, MORE);
    assert_eq!(s.reel.timeline.visible().len(), 144);
    assert!(s.ui.hit(PAN).is_some());
    s.apply(Activate(UNDO));
    assert_eq!(s.reel.sequence().len(), 288);
}
#[test]
fn all_lanes_drag_and_restore_before_switching_tools() {
    let mut s = setup();
    for i in (0..8).step_by(2) {
        for k in i..i + 2 {
            let r = s.ui.hit(SHIFT + k).unwrap().rect;
            s.pointer(1, r.cx(), r.cy());
            s.pointer(0, r.cx() + r.w / 8., r.cy());
            s.pointer(2, r.cx() + r.w / 4., r.cy());
            assert_eq!(s.reel.track(k as usize).offset, 72);
            s.apply(Activate(UNDO));
            assert_eq!(s.reel.track(k as usize).offset, 0);
            s.apply(Set(GAIN + k, 54.));
            click(&mut s, MUTE + k);
            click(&mut s, MUTE + k);
            assert_eq!(s.reel.track(k as usize).gain, 54);
        }
        click(&mut s, CHANNELS)
    }
    let r = s.ui.hit(SHIFT).unwrap().rect;
    s.pointer(1, r.cx(), r.cy());
    s.pointer(3, 0., 0.);
    assert!(!s.reel.timeline.dragging());
    s.apply(Activate(PLAY));
    s.show_postcards();
    assert!(!s.reel.transport.playing);
}
#[test]
fn edited_wav_matches_the_playback_buffer() {
    let mut s = setup();
    s.apply(Set(IN, 60.));
    s.apply(Set(OUT, 160.));
    s.apply(Set(SEEK, 90.));
    s.apply(Activate(SPLIT));
    s.apply(Activate(CUT));
    s.apply(Activate(SOLO + 1));
    let pcm = s.reel.pcm();
    assert_eq!(pcm.len(), 30000);
    assert!(pcm.iter().any(|v| v.abs() > 0.01));
    s.apply(Activate(EXPORT));
    let (name, wav) = s.reel.output.take().unwrap();
    assert!(name.ends_with(".wav"));
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(&wav[8..12], b"WAVE");
    assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 24000);
    assert_eq!(wav.len(), 44 + 2 * pcm.len());
    for (bytes, sample) in wav[44..].chunks_exact(2).zip(pcm.iter()) {
        assert_eq!(
            i16::from_le_bytes([bytes[0], bytes[1]]),
            (*sample * 32767.).round() as i16
        )
    }
    s.apply(Activate(MUTE + 1));
    assert!(s.reel.pcm().iter().all(|&s| s == 0.));
}
#[test]
fn desktop_phone_zoom_and_compact_bounds() {
    let mut s = setup();
    for (w, h) in [
        (300., 640.),
        (390., 844.),
        (639., 1309.),
        (820., 600.),
        (900., 600.),
        (1280., 800.),
    ] {
        s.resize_viewport(w, h, 1.25);
        for _ in 0..2 {
            s.render(2.);
            for hit in &s.ui.hits {
                let r = hit.rect;
                assert!(
                    r.x >= 0. && r.right() <= w + 0.1 && r.bottom() <= s.layout.height + 0.1,
                    "{} {w} {r:?} {}",
                    hit.label,
                    s.layout.height
                );
                if let Role::Slider { min, max, value } = hit.role {
                    assert!((min..=max).contains(&value))
                }
            }
            if w == 900. {
                assert!(s.layout.height <= 600.)
            }
            if w < 820. {
                s.apply(Activate(GRID));
            }
            s.apply(Activate(MORE))
        }
        for _ in 0..2 {
            s.apply(Activate(LESS))
        }
    }
}
#[test]
fn playback_uses_time_and_sleeps_after_stop() {
    let mut s = setup();
    s.apply(Set(SEEK, 24.));
    s.apply(Activate(PLAY));
    assert!(s.render(0.5));
    assert_eq!(s.reel.transport.frame(), 36);
    s.apply(Activate(LOOP));
    s.render(12.);
    assert_eq!(s.reel.transport.frame(), 36);
    s.apply(Activate(LOOP));
    s.render(12.);
    assert!(!s.reel.transport.playing);
    assert!(!s.render(1.));
    s.apply(Activate(PLAY));
    s.toggle_commands();
    assert!(!s.reel.transport.playing);
}

#[test]
fn remove_prompt_only_undoes_the_original_cut() {
    let mut s = setup();
    for change in [Set(GAIN, 48.), Activate(CLIP + 1)] {
        click(&mut s, SPLIT);
        click(&mut s, CUT);
        assert!(s.ui.hits.iter().any(|h| h.id != UNDO && h.label == "Undo"));
        s.apply(change);
        s.render(0.1);
        assert!(!s.ui.hits.iter().any(|h| h.id != UNDO && h.label == "Undo"));
        if matches!(change, Set(_, _)) {
            s.apply(Activate(UNDO));
            s.apply(Activate(UNDO));
            s.apply(Activate(UNDO));
            s.render(0.1);
        }
    }
}

#[test]
fn skim_does_not_seek_and_undo_aborts_live_offset_drag() {
    let mut s = setup();
    let before = s.reel.transport.frame();
    let mix = s.reel.pcm();
    let b = s.ui.hit(SHIFT).unwrap().rect;
    for x in [b.x + 10., b.cx(), b.right() - 10.] {
        s.pointer(0, x, b.cy());
        s.render(0.1);
        assert_eq!(s.reel.transport.frame(), before);
        assert!(std::sync::Arc::ptr_eq(&mix, &s.reel.pcm()));
        assert_eq!(s.ui.hit(UNDO).unwrap().state, ControlState::Disabled);
    }
    s.pointer(1, b.cx(), b.cy());
    s.pointer(0, b.cx() - b.w / 8., b.cy());
    s.render(0.1);
    assert_eq!(s.reel.track(0).offset, -36);
    s.apply(Activate(UNDO));
    assert!(!s.reel.timeline.dragging());
    s.pointer(2, b.right(), b.cy());
    s.render(0.1);
    assert_eq!(s.reel.track(0).offset, 0);
    assert_eq!(s.ui.hit(UNDO).unwrap().state, ControlState::Disabled);
}
