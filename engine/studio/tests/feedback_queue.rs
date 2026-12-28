use forma_engine::Action::{Activate, Set};
use forma_studio::{reel::*, Studio};

#[test]
fn queued_audio_notice_does_not_replace_cut_undo_or_allow_late_activation() {
    let mut s = Studio::default();
    s.show_reel();
    s.resize_viewport(1120., 720., 1.);
    s.render(1.);
    s.apply(Activate(SPLIT));
    let before = s.reel.sequence().clone();
    s.apply(Activate(CUT));
    s.render(0.1);
    let undo =
        s.ui.hits
            .iter()
            .find(|h| h.id != UNDO && h.label == "Undo")
            .unwrap()
            .id;
    s.reel.notify("Audio output unavailable");
    s.render(0.1);
    assert_eq!(s.ui.description(undo), Some("Section removed"));
    s.apply(Activate(undo));
    assert_eq!(s.reel.sequence(), &before);
    assert!(s.render(1.));
    assert!(s.ui.hit(undo).is_none());
    assert!(!s.render(4.));
    s.apply(Set(GAIN, 57.));
    s.apply(Activate(undo));
    assert_eq!(s.reel.precise_track(0).gain, 57.);
}
