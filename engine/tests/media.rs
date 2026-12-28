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

#[test]
fn frame_meter_matches_the_export_after_offsets_cuts_and_solo() {
    use forma_engine::media::*;
    let mut seq = Sequence::new(8);
    seq.split(2);
    seq.split(4);
    seq.remove(3);
    let sources = vec![vec![0.55; 24], vec![-0.2; 24]];
    let mut tracks = [AudioTrack::default(); 2];
    tracks[0].offset = 1;
    tracks[1].offset = -1;
    tracks[0].gain = 200;
    for solo in [false, true] {
        tracks[1].solo = solo;
        let mix = mix_pcm(&seq, 3, &tracks, &sources);
        let mut scratch = [0.; 3];
        for frame in seq.runs().into_iter().flatten() {
            mix_block(&mut scratch, frame, 3, &tracks, &sources);
            let start = seq.output(frame) as usize * 3;
            assert_eq!(scratch, mix[start..start + 3]);
        }
    }
}

#[test]
fn fractional_gain_reaches_pcm_and_survives_mute() {
    let track = AudioTrack::default().with_gain(73.456_f32);
    let samples = vec![vec![0.5; 2]];
    let seq = Sequence::new(2);
    let pcm = mix_pcm(&seq, 1, &[track], &samples);
    assert!((pcm[0] - 0.36728).abs() < 1e-6);
    let muted = AudioTrack {
        muted: true,
        ..track
    };
    assert_eq!(mix_pcm(&seq, 1, &[muted], &samples), vec![0.; 2]);
    assert_eq!(muted.gain, track.gain);
}

#[test]
fn preview_round_trips_frames_without_changing_transport_or_targets() {
    use forma_engine::{rect, Canvas, Controls, Fonts, Surface};
    let mut image = Surface::new(855, 450).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        fonts: &Fonts::default(),
        scale: 1.25,
    };
    let mut ui = Controls::default();
    let mut line = Timeline::new(5, 288);
    let seq = Sequence::new(288);
    let r = rect(21.3, 146., 631.7, 80.);
    for pass in 0..4 {
        if pass > 0 {
            line.zoom(157, true);
        }
        ui.begin(0.);
        line.filmstrip(&mut ui, &mut p, r, 24, 157, |_, _, _| {});
        line.finish(&mut ui, &mut p, &seq, 157, r.bottom());
        let targets = ui.hits.len();
        for f in line.visible() {
            assert_eq!(line.frame_at(line.x(f)), f);
        }
        let visible = line.visible();
        assert_eq!(line.frame_at(-100.), visible.start);
        assert_eq!(line.frame_at(r.right() + 100.), visible.end - 1);
        for x in [r.x + 1., r.cx(), r.right() - 1.] {
            assert_eq!(line.pointer(&mut ui, 0, x, r.y + 4.), (false, None));
            ui.pointer(0, x, r.y + 4.);
            let mut shown = None;
            line.preview(
                &mut ui,
                &mut p,
                &seq,
                24,
                rect(0., 120., 684., 240.),
                |_, b, f| {
                    assert!(b.x >= 0. && b.right() <= 684.);
                    assert!(b.y >= r.bottom() && b.bottom() <= 360.);
                    shown = Some(f);
                },
            );
            assert_eq!(shown, Some(line.frame_at(x)));
            assert_eq!(ui.hits.len(), targets);
            assert!(!line.dragging());
        }
        line.cancel();
        line.preview(
            &mut ui,
            &mut p,
            &seq,
            24,
            rect(0., 120., 684., 240.),
            |_, _, _| panic!("cancelled preview"),
        );
    }
}

#[test]
fn transport_settles_on_original_masks_and_respects_reduced_motion() {
    use forma_engine::{rect, Canvas, Controls, Fonts, Glyph, Surface};
    for scale in [1., 1.25, 2.] {
        let fonts = Fonts::default();
        let mut ui = Controls::default();
        let mut image = Surface::new(88, 88).unwrap();
        let mut reference = image.clone();
        let r = rect(0., 0., 44., 44.);
        for (playing, reduced) in [(false, false), (true, false), (false, true), (true, true)] {
            ui.reduced = reduced;
            for step in 0..80 {
                image.data_mut().fill(0);
                let mut p = Canvas {
                    pixels: &mut image,
                    fonts: &fonts,
                    scale,
                };
                ui.begin(1. / 60.);
                play_button(&mut ui, &mut p, 1, r, playing, 15.);
                assert_eq!(
                    ui.hit(1).unwrap().label,
                    if playing { "Pause" } else { "Play" }
                );
                if ui.reduced {
                    assert!(!ui.moving)
                }
                if !ui.moving {
                    break;
                }
                assert!(step < 79);
            }
            reference.data_mut().fill(0);
            let mut p = Canvas {
                pixels: &mut reference,
                fonts: &fonts,
                scale,
            };
            p.dot(22., 22., 15., ui.theme.ink);
            p.glyph(
                if playing { Glyph::Pause } else { Glyph::Play },
                22.,
                22.,
                18.,
                ui.theme.paper,
            );
            assert!(reference.data() == image.data(), "rest changed at {scale}x");
        }
    }
}

#[test]
fn edit_trace_is_one_shot_and_sleeping_in_reduced_motion() {
    use forma_engine::{rect, Canvas, Controls, Fonts, Surface};
    let mut image = Surface::new(480, 220).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        fonts: &Fonts::default(),
        scale: 1.,
    };
    let mut ui = Controls::default();
    for reduced in [false, true] {
        ui.reduced = reduced;
        for edges in [120.0..120.0, 45.0..210.0] {
            for restore in [true, false] {
                let mut trace = EditTrace::new(restore);
                let mut paints = 0;
                for _ in 0..30 {
                    ui.begin(1. / 60.);
                    let active = trace.paint(
                        &mut ui,
                        &mut p,
                        rect(20., 32., 400., 55.),
                        edges.clone(),
                        [rect(20., 92., 400., 48.)].into_iter(),
                    );
                    assert_eq!(ui.moving, active);
                    paints += usize::from(active);
                }
                assert_eq!(paints, if reduced { 0 } else { 23 });
            }
        }
    }
}
