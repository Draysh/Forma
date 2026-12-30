use forma_engine::Action::{Activate, Set};
use forma_studio::{
    reel::{self, cutroom::*},
    Studio,
};

fn player(width: f32, height: f32, scale: f32) -> Studio {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_player();
    s.resize_viewport(width, height, scale);
    s.components.library.viewport = Some((0., height));
    s.render(2.);
    s
}

fn click(s: &mut Studio, id: u32) {
    let b = s.ui.hit(id).expect("missing action").rect;
    s.pointer(1, b.cx(), b.cy());
    s.pointer(2, b.cx(), b.cy());
    s.render(0.1);
}

#[test]
fn single_inspector_keeps_video_and_timeline_fixed() {
    let mut s = player(1280., 840., 1.);
    let b = s.ui.hit(reel::VIDEO).unwrap().rect;
    assert_eq!(b, forma_engine::rect(32., 72., 960., 540.));
    let lane = s.ui.hit(reel::SHIFT + 1).unwrap().rect;
    for tab in [INDEX, MONITOR, FILES] {
        click(&mut s, tab);
        assert!(s.ui.hit(tab).unwrap().rect.x > b.right());
        assert_eq!(s.ui.hit(reel::VIDEO).unwrap().rect, b);
        assert_eq!(s.ui.hit(reel::SHIFT + 1).unwrap().rect, lane);
        assert!(s.ui.hit(reel::EXPORT).unwrap().rect.x > b.right());
        assert!(s.ui.hit(reel::PLAY).unwrap().rect.y >= b.bottom());
        assert_eq!(s.ui.hit(FIND).is_some(), tab == INDEX);
        assert_eq!(s.ui.hit(GUIDES).is_some(), tab == MONITOR);
    }
    click(&mut s, reel::CLIP + 1);
    assert_eq!(s.reel.current, 1);
    click(&mut s, FAVORITE);
    s.apply(Set(reel::SEEK, 78.));
    click(&mut s, CINEMA);
    assert_eq!(s.ui.hit(reel::VIDEO).unwrap().rect.w, 1280.);
    assert!(s.ui.hit(reel::SPLIT).is_none());
    click(&mut s, CINEMA);
    assert_eq!(s.reel.transport.frame(), 78);
    click(&mut s, MIXER);
    assert!(s.ui.hit(reel::GAIN + 7).is_some());
    click(&mut s, MIXER);
    assert_eq!(s.ui.hit(reel::VIDEO).unwrap().rect, b);
    click(&mut s, GALLERY);
    let first = s.ui.hit(reel::CLIP).unwrap().rect;
    assert_eq!(first.y, s.ui.hit(reel::CLIP + 2).unwrap().rect.y);
    click(&mut s, reel::CLIP + 2);
    assert_eq!(s.ui.hit(reel::VIDEO).unwrap().rect, b);
    s.show_cutroom();
    s.render(2.);
    assert!(s.ui.hit(GRIP).is_some());
}

#[test]
fn scales_from_phone_to_wide_desktop_without_overlapping_transport() {
    let mut s = player(390., 844., 1.);
    s.set_os_reduce(true);
    for (w, h, scale) in [
        (300., 600., 1.),
        (390., 844., 2.),
        (752., 980., 1.),
        (760., 640., 1.),
        (850., 668., 1.),
        (900., 600., 1.),
        (991., 740., 1.),
        (992., 640., 1.25),
        (992., 700., 1.25),
        (1030., 720., 1.),
        (1280., 668., 1.),
        (1280., 720., 1.),
        (1280., 840., 1.5),
        (1920., 1080., 1.),
        (2560., 1440., 1.),
        (3440., 1000., 1.),
    ] {
        s.resize_viewport(w, h, scale);
        s.components.library.viewport = Some((0., h));
        for mode in [FILES, MONITOR, INDEX] {
            s.apply(Activate(mode));
            s.render(2.);
            for hit in &s.ui.hits {
                let b = hit.rect;
                assert!(
                    b.x >= 0.
                        && b.right() <= w + 0.1
                        && b.y >= 0.
                        && b.bottom() <= s.layout.height + 0.1,
                    "{} {w} {b:?}",
                    hit.label
                );
            }
            let b = s.ui.hit(reel::VIDEO).unwrap().rect;
            assert!((b.w / b.h - 16. / 9.).abs() < 0.001);
            if w < 760. {
                assert_eq!(b.w, w - 32.);
            } else {
                assert_eq!(s.layout.height, h.max(640.));
                assert!(b.right() < s.ui.hit(mode).unwrap().rect.x);
                assert!(
                    s.ui.hit(FAVORITE).unwrap().rect.right() < s.ui.hit(CINEMA).unwrap().rect.x
                );
                assert!(s.ui.hit(reel::PLAY).unwrap().rect.y >= b.bottom());
            }
            if w >= 992. {
                assert!(b.h >= ((w - 320.) * 9. / 16.).min(h - 300.) - 0.1);
                let m = s.ui.hit(MIXER).unwrap().rect;
                let u = s.ui.hit(reel::UNDO).unwrap().rect;
                for id in reel::PLAY..=reel::LOOP {
                    let a = s.ui.hit(id).unwrap().rect;
                    assert!(
                        m.right() < a.x && a.right() < u.x && a.y >= b.bottom(),
                        "{id} {a:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn couture_keeps_the_classic_picture_and_timeline_bounds() {
    for (w, h) in [(390., 844.), (1280., 800.), (1280., 840.), (1920., 1080.)] {
        let mut s = player(w, h, 1.);
        let geometry = |s: &Studio| {
            [reel::VIDEO, reel::PLAY, reel::SHIFT].map(|id| s.ui.hit(id).unwrap().rect)
        };
        let classic = geometry(&s);
        s.ui.set_couture(true);
        s.set_glass(false);
        s.render(0.);
        assert_eq!(geometry(&s), classic);
        if w >= 1280. {
            for tab in [MONITOR, INDEX, FILES] {
                click(&mut s, tab);
                assert_eq!(geometry(&s), classic);
            }
            click(&mut s, GALLERY);
            assert_eq!(
                s.ui.hit(reel::CLIP).unwrap().rect.y,
                s.ui.hit(reel::CLIP + 2).unwrap().rect.y
            );
        }
    }
}
