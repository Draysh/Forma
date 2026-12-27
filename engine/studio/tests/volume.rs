use forma_engine::{Action, Role};
use forma_studio::{mixer::*, Studio};
#[test]
fn same_row_handles_two_ranges_focus_scale_mute_and_copy() {
    for (max, w, scale) in [(100, 320., 2.), (255, 510., 1.5)] {
        let mut s = Studio::default();
        s.set_liquid(true);
        s.show_volume(max);
        s.resize(w, scale);
        s.render(2.);
        assert_eq!(s.image.width(), (w * scale) as u32);
        let b = s.ui.hit(LEVEL).unwrap().rect;
        assert!(matches!(s.ui.hit(LEVEL).unwrap().role, Role::Slider{max:m,..} if m==max as f32));
        for phase in [1, 2] {
            s.pointer(phase, b.right() - 1., b.cy());
        }
        assert_eq!(s.volume.unwrap().level(), max);
        s.ui.focus = Some(LEVEL);
        s.ui.tab(false);
        assert_eq!(s.ui.focus, Some(LEVEL + 1));
        s.key(LEVEL + 1, true);
        s.key(LEVEL + 1, false);
        assert_eq!(s.volume.unwrap().output(), 0);
        s.apply(Action::Activate(COPY_LEVEL));
        assert_eq!(
            s.copy.take().unwrap(),
            format!(r#"{{"level":{max},"maximum":{max},"muted":true}}"#)
        );
        s.copied(true);
        s.render(0.1);
        assert_eq!(s.ui.hit(COPY_LEVEL).unwrap().label, "Copied");
        s.apply(Action::Activate(LEVEL + 1));
        assert_eq!(s.volume.unwrap().output(), max);
        s.apply(Action::Activate(RESTORE_LEVEL));
        assert_eq!(s.volume.unwrap(), initial(max));
        s.show_library(0);
        s.render(2.);
        assert!(s.volume.is_none() && s.ui.hit(1000).is_some());
    }
}
