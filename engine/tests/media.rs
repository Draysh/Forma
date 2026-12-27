use forma_engine::media::*;
#[test]
fn selection_uses_stable_ids_and_only_returns_visible_cells() {
    let mut grid = ClipGrid::default();
    let list = [10, 20, 30, 40, 50, 60, 70];
    grid.select(&list, 1, false, false);
    grid.page(1, 7, 4);
    assert_eq!(grid.visible(7, 4), 4..7);
    grid.select(&list, 5, true, false);
    assert_eq!(
        grid.selected().iter().copied().collect::<Vec<_>>(),
        [20, 30, 40, 50, 60]
    );
    grid.select(&list, 3, false, true);
    assert!(!grid.selected().contains(&40));
    grid.select(&[10, 40, 20, 70], 3, true, false);
    assert_eq!(grid.selected().len(), 3);
    grid.page(i32::MAX, 1_000_001, 4);
    assert_eq!(grid.visible(1_000_001, 4), 1_000_000..1_000_001);
    assert_eq!(grid.visible(0, 0), 0..0);
}
#[test]
fn edits_keep_a_playable_range_and_map_both_directions() {
    let mut s = Sequence::new(120);
    assert!(s.trim(10..110));
    assert!(s.split(30) && s.split(60) && s.split(90));
    assert!(!s.split(30));
    assert!(s.remove(30) && s.remove(100));
    assert_eq!(s.runs(), [10..30, 60..90]);
    assert_eq!(s.len(), 50);
    for i in 0..s.len() {
        assert_eq!(s.output(s.source(i)), i)
    }
    assert_eq!(s.output(44), 20);
    assert_eq!(s.source(999), 89);
    assert!(!s.trim(30..60));
    assert!(s.trim(59..61));
    assert_eq!(s.len(), 1);
    assert!(!s.remove(60));
    assert!(!s.trim(9..9));
    assert!(!s.trim(0..121));
}
#[test]
fn frame_clock_skips_gaps_handles_late_ticks_and_stops() {
    let mut seq = Sequence::new(120);
    seq.split(20);
    seq.split(40);
    seq.remove(20);
    for hz in [30, 60, 144] {
        let mut t = Transport::default();
        t.looping = true;
        t.toggle(&seq);
        for _ in 0..hz {
            t.advance(&seq, 24, 1. / hz as f64)
        }
        assert_eq!(t.frame(), 44);
        t.advance(&seq, 24, 10.);
        assert_eq!(t.frame(), 84);
        t.looping = false;
        t.advance(&seq, 24, 10.);
        assert_eq!(t.frame(), 119);
        assert!(!t.playing);
        t.toggle(&seq);
        assert_eq!(t.frame(), 0);
        t.seek(&seq, 40);
        t.step(&seq, -1);
        assert_eq!(t.frame(), 19);
    }
}
#[test]
fn mix_uses_whole_frames_solo_mute_gain_and_both_offset_directions() {
    let mut seq = Sequence::new(6);
    seq.split(2);
    seq.split(4);
    seq.remove(2);
    let src = [vec![0.1, 0.2, 0.3, 0.4, 0.5, 0.6], vec![0.1; 6]];
    let mut tracks = [AudioTrack::default(); 2];
    tracks[0].offset = 1;
    tracks[0].gain = 200;
    tracks[0].solo = true;
    assert_eq!(mix_pcm(&seq, 1, &tracks, &src), [0., 0.2, 0.8, 1.]);
    tracks[0].offset = -1;
    assert_eq!(mix_pcm(&seq, 1, &tracks, &src), [0.4, 0.6, 1., 0.]);
    tracks[0].muted = true;
    assert_eq!(mix_pcm(&seq, 1, &tracks, &src), [0.; 4]);
    tracks[0].solo = false;
    assert_eq!(mix_pcm(&seq, 1, &tracks, &src), [0.1; 4]);
    assert_eq!(peaks(&[-0.4, 0.2, 0.3], 2), [0.4, 0.3]);
}
#[test]
fn anchored_zoom_keeps_focus_and_pan_clamps() {
    let mut t = Timeline::new(40, 288);
    t.zoom(72, true);
    assert_eq!(t.visible(), 36..180);
    t.pan(999);
    assert_eq!(t.visible(), 144..288);
    t.reveal(72);
    assert!(t.visible().contains(&72));
    for _ in 0..8 {
        t.zoom(72, true)
    }
    assert_eq!(t.visible().len(), 12);
    for _ in 0..8 {
        t.zoom(72, false)
    }
    assert_eq!(t.visible(), 0..288)
}
